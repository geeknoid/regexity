//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_003";
regexity::regex!(Native0, "^\\.\\/", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\.\\/", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\.\\\\", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\.\\\\", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^### ", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^### ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^www\\.", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^www\\.", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^validate Import", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^validate Import", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^@yarnpkg\\/plugin-", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^@yarnpkg\\/plugin-", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^MultiWebpackOptions ", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^MultiWebpackOptions ", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^- \\/children:", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^- \\/children:", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^cloudflare:", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^cloudflare:", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^git:\\/\\/", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^git:\\/\\/", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^webpack\\/lib\\/", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^webpack\\/lib\\/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^\\/@fs", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^\\/@fs", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^@vue\\/", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^@vue\\/", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^StackTrace\\.js$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^StackTrace\\.js$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^no default$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^no default$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^universal$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^universal$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^data$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^data$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^readme\\.md$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^readme\\.md$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^code$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^code$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^package\\/readme\\.md$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^package\\/readme\\.md$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^TSLCore\\.js$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^TSLCore\\.js$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^webworker$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^webworker$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^web$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^web$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^astro$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^astro$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^output$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^output$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^__metadata:$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^__metadata:$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^html\\b", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^html\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\bhtml", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\bhtml", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\bReflect", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\bReflect", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\b__p \\+= '';", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\b__p \\+= '';", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\bjson\\b", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\bjson\\b", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\bshowlinemods\\b", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\bshowlinemods\\b", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11793usize,
        id: "cd16f61ee0d47fae",
        pattern: "^\\.\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-pattern/src/TestPathPatterns.ts",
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
        index: 11796usize,
        id: "cd17451ee0d505eb",
        pattern: "^\\.\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-pattern/src/TestPathPatterns.ts",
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
        index: 8665usize,
        id: "d3b52032f332513c",
        pattern: "^### ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/backend/response.ts",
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
        index: 12956usize,
        id: "d5bc113fa84910f6",
        pattern: "^www\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/sessionSidebar.tsx",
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
        index: 12935usize,
        id: "d6c0f1a5cd77559c",
        pattern: "^validate Import",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 10666usize,
        id: "e286ac3c639a9c66",
        pattern: "^@yarnpkg\\/plugin-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-builder/sources/tools/isDynamicLib.ts",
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
        index: 10805usize,
        id: "e3cd3d75453b387b",
        pattern: "^MultiWebpackOptions ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/generate-types-config.js",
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
        index: 10293usize,
        id: "e8a4193867c19620",
        pattern: "^- \\/children:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/matchers/toMatchAriaSnapshot.ts",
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
        index: 12420usize,
        id: "ea9e0d70e450a838",
        pattern: "^cloudflare:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/cloudflare/src/index.ts",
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
        index: 12542usize,
        id: "efc246f0eeaefcdf",
        pattern: "^git:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/rollupLicensePlugin.ts",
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
        index: 12946usize,
        id: "f090f74b7afb0ae9",
        pattern: "^webpack\\/lib\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/serialization.js",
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
        index: 11821usize,
        id: "f6b7496d04bc5c9b",
        pattern: "^\\/@fs",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/assets/endpoint/dev.ts",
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
        index: 10665usize,
        id: "fc1e63348b534718",
        pattern: "^@vue\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/release.js",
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
        index: 10853usize,
        id: "02a54470a06a591b",
        pattern: "^StackTrace\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/StackTrace.js",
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
        index: 12733usize,
        id: "0d424d861d9af5b1",
        pattern: "^no default$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/default-case.js",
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
        index: 12890usize,
        id: "1a0dbef4682e7c36",
        pattern: "^universal$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12437usize,
        id: "1b1a9fc8a4d9a52f",
        pattern: "^data$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 12817usize,
        id: "7a4fe4bc60f9e694",
        pattern: "^readme\\.md$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/exportable-manifest/src/index.ts",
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
        index: 12421usize,
        id: "805ff26726325c84",
        pattern: "^code$",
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
        index: 12779usize,
        id: "96c8ce9a9c3a8459",
        pattern: "^package\\/readme\\.md$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/publish/extractManifestFromPacked.ts",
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
        index: 10858usize,
        id: "9dbd02e1e220e7c2",
        pattern: "^TSLCore\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/StackTrace.js",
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
        index: 12947usize,
        id: "ac60fb278b4716e9",
        pattern: "^webworker$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12945usize,
        id: "b137eef0950b7393",
        pattern: "^web$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/target.js",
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
        index: 12387usize,
        id: "db6d82aef57632ec",
        pattern: "^astro$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/create-vite.ts",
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
        index: 12772usize,
        id: "f2626d05cbd989e4",
        pattern: "^output$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/options/mergeOptions.ts",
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
        index: 12356usize,
        id: "f68dde43e946cf44",
        pattern: "^__metadata:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/scriptUtils.ts",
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
        index: 12569usize,
        id: "cc35613dadb30d5e",
        pattern: "^html\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/printer-html.js",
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
        index: 7915usize,
        id: "4ced2c266d60bcf6",
        pattern: "\\bhtml",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 7799usize,
        id: "ab38513693c655a8",
        pattern: "\\bReflect",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 7861usize,
        id: "ca90b22b3a6840dc",
        pattern: "\\b__p \\+= '';",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 7926usize,
        id: "1236d19b014c8ee7",
        pattern: "\\bjson\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/ajax.js",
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
        index: 7978usize,
        id: "37a72de761e348af",
        pattern: "\\bshowlinemods\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
    fn setup_rust_cd16f61ee0d47fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD16F61EE0D47FAE,
        GROUP_NAME,
        "count_rust_pattern_cd16f61ee0d47fae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd16f61ee0d47fae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd16f61ee0d47fae)]
    fn rust_cd16f61ee0d47fae(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd16f61ee0d47fae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd16f61ee0d47fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD16F61EE0D47FAE,
        GROUP_NAME,
        "count_rust_pattern_cd16f61ee0d47fae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd16f61ee0d47fae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd16f61ee0d47fae)]
    fn reference_cd16f61ee0d47fae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd16f61ee0d47fae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd17451ee0d505eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD17451EE0D505EB,
        GROUP_NAME,
        "count_rust_pattern_cd17451ee0d505eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd17451ee0d505eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd17451ee0d505eb)]
    fn rust_cd17451ee0d505eb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd17451ee0d505eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd17451ee0d505eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD17451EE0D505EB,
        GROUP_NAME,
        "count_rust_pattern_cd17451ee0d505eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd17451ee0d505eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd17451ee0d505eb)]
    fn reference_cd17451ee0d505eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd17451ee0d505eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3b52032f332513c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3B52032F332513C,
        GROUP_NAME,
        "count_rust_pattern_d3b52032f332513c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3b52032f332513c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3b52032f332513c)]
    fn rust_d3b52032f332513c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3b52032f332513c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3b52032f332513c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3B52032F332513C,
        GROUP_NAME,
        "count_rust_pattern_d3b52032f332513c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3b52032f332513c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3b52032f332513c)]
    fn reference_d3b52032f332513c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3b52032f332513c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5bc113fa84910f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D5BC113FA84910F6, GROUP_NAME, "count_rust_www_d5bc113fa84910f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5bc113fa84910f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5bc113fa84910f6)]
    fn rust_d5bc113fa84910f6(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5bc113fa84910f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5bc113fa84910f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5BC113FA84910F6,
        GROUP_NAME,
        "count_rust_www_d5bc113fa84910f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5bc113fa84910f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5bc113fa84910f6)]
    fn reference_d5bc113fa84910f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5bc113fa84910f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6c0f1a5cd77559c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6C0F1A5CD77559C,
        GROUP_NAME,
        "count_rust_validate_import_d6c0f1a5cd77559c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6c0f1a5cd77559c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6c0f1a5cd77559c)]
    fn rust_d6c0f1a5cd77559c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6c0f1a5cd77559c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6c0f1a5cd77559c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6C0F1A5CD77559C,
        GROUP_NAME,
        "count_rust_validate_import_d6c0f1a5cd77559c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6c0f1a5cd77559c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6c0f1a5cd77559c)]
    fn reference_d6c0f1a5cd77559c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6c0f1a5cd77559c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e286ac3c639a9c66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E286AC3C639A9C66,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_e286ac3c639a9c66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e286ac3c639a9c66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e286ac3c639a9c66)]
    fn rust_e286ac3c639a9c66(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e286ac3c639a9c66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e286ac3c639a9c66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E286AC3C639A9C66,
        GROUP_NAME,
        "count_rust_yarnpkg_plugin_e286ac3c639a9c66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e286ac3c639a9c66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e286ac3c639a9c66)]
    fn reference_e286ac3c639a9c66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e286ac3c639a9c66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3cd3d75453b387b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3CD3D75453B387B,
        GROUP_NAME,
        "count_rust_multiwebpackoptions_e3cd3d75453b387b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3cd3d75453b387b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3cd3d75453b387b)]
    fn rust_e3cd3d75453b387b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3cd3d75453b387b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3cd3d75453b387b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3CD3D75453B387B,
        GROUP_NAME,
        "count_rust_multiwebpackoptions_e3cd3d75453b387b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3cd3d75453b387b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3cd3d75453b387b)]
    fn reference_e3cd3d75453b387b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3cd3d75453b387b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8a4193867c19620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8A4193867C19620,
        GROUP_NAME,
        "count_rust_children_e8a4193867c19620"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8a4193867c19620)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8a4193867c19620)]
    fn rust_e8a4193867c19620(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8a4193867c19620"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8a4193867c19620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8A4193867C19620,
        GROUP_NAME,
        "count_rust_children_e8a4193867c19620"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8a4193867c19620)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8a4193867c19620)]
    fn reference_e8a4193867c19620(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8a4193867c19620"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea9e0d70e450a838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA9E0D70E450A838,
        GROUP_NAME,
        "count_rust_cloudflare_ea9e0d70e450a838"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea9e0d70e450a838)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea9e0d70e450a838)]
    fn rust_ea9e0d70e450a838(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea9e0d70e450a838"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea9e0d70e450a838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA9E0D70E450A838,
        GROUP_NAME,
        "count_rust_cloudflare_ea9e0d70e450a838"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea9e0d70e450a838)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea9e0d70e450a838)]
    fn reference_ea9e0d70e450a838(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea9e0d70e450a838"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efc246f0eeaefcdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EFC246F0EEAEFCDF, GROUP_NAME, "count_rust_git_efc246f0eeaefcdf")]
    #[bench::empty(args = (0usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efc246f0eeaefcdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efc246f0eeaefcdf)]
    fn rust_efc246f0eeaefcdf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efc246f0eeaefcdf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efc246f0eeaefcdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFC246F0EEAEFCDF,
        GROUP_NAME,
        "count_rust_git_efc246f0eeaefcdf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efc246f0eeaefcdf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efc246f0eeaefcdf)]
    fn reference_efc246f0eeaefcdf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efc246f0eeaefcdf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f090f74b7afb0ae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F090F74B7AFB0AE9,
        GROUP_NAME,
        "count_rust_webpack_lib_f090f74b7afb0ae9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f090f74b7afb0ae9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f090f74b7afb0ae9)]
    fn rust_f090f74b7afb0ae9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f090f74b7afb0ae9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f090f74b7afb0ae9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F090F74B7AFB0AE9,
        GROUP_NAME,
        "count_rust_webpack_lib_f090f74b7afb0ae9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f090f74b7afb0ae9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f090f74b7afb0ae9)]
    fn reference_f090f74b7afb0ae9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f090f74b7afb0ae9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6b7496d04bc5c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6B7496D04BC5C9B, GROUP_NAME, "count_rust_fs_f6b7496d04bc5c9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6b7496d04bc5c9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6b7496d04bc5c9b)]
    fn rust_f6b7496d04bc5c9b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6b7496d04bc5c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6b7496d04bc5c9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6B7496D04BC5C9B,
        GROUP_NAME,
        "count_rust_fs_f6b7496d04bc5c9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6b7496d04bc5c9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6b7496d04bc5c9b)]
    fn reference_f6b7496d04bc5c9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6b7496d04bc5c9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc1e63348b534718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC1E63348B534718, GROUP_NAME, "count_rust_vue_fc1e63348b534718")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc1e63348b534718)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc1e63348b534718)]
    fn rust_fc1e63348b534718(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc1e63348b534718"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc1e63348b534718(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC1E63348B534718,
        GROUP_NAME,
        "count_rust_vue_fc1e63348b534718"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc1e63348b534718)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc1e63348b534718)]
    fn reference_fc1e63348b534718(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc1e63348b534718"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02a54470a06a591b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02A54470A06A591B,
        GROUP_NAME,
        "count_rust_stacktrace_js_02a54470a06a591b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02a54470a06a591b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02a54470a06a591b)]
    fn rust_02a54470a06a591b(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02a54470a06a591b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02a54470a06a591b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02A54470A06A591B,
        GROUP_NAME,
        "count_rust_stacktrace_js_02a54470a06a591b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02a54470a06a591b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02a54470a06a591b)]
    fn reference_02a54470a06a591b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02a54470a06a591b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d424d861d9af5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D424D861D9AF5B1,
        GROUP_NAME,
        "count_rust_no_default_0d424d861d9af5b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d424d861d9af5b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d424d861d9af5b1)]
    fn rust_0d424d861d9af5b1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d424d861d9af5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d424d861d9af5b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D424D861D9AF5B1,
        GROUP_NAME,
        "count_rust_no_default_0d424d861d9af5b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d424d861d9af5b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d424d861d9af5b1)]
    fn reference_0d424d861d9af5b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d424d861d9af5b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a0dbef4682e7c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A0DBEF4682E7C36,
        GROUP_NAME,
        "count_rust_universal_1a0dbef4682e7c36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a0dbef4682e7c36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a0dbef4682e7c36)]
    fn rust_1a0dbef4682e7c36(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a0dbef4682e7c36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a0dbef4682e7c36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A0DBEF4682E7C36,
        GROUP_NAME,
        "count_rust_universal_1a0dbef4682e7c36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a0dbef4682e7c36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a0dbef4682e7c36)]
    fn reference_1a0dbef4682e7c36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a0dbef4682e7c36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b1a9fc8a4d9a52f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B1A9FC8A4D9A52F, GROUP_NAME, "count_rust_data_1b1a9fc8a4d9a52f")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b1a9fc8a4d9a52f)]
    fn rust_1b1a9fc8a4d9a52f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b1a9fc8a4d9a52f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b1a9fc8a4d9a52f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B1A9FC8A4D9A52F,
        GROUP_NAME,
        "count_rust_data_1b1a9fc8a4d9a52f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b1a9fc8a4d9a52f)]
    fn reference_1b1a9fc8a4d9a52f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b1a9fc8a4d9a52f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a4fe4bc60f9e694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A4FE4BC60F9E694,
        GROUP_NAME,
        "count_rust_readme_md_7a4fe4bc60f9e694"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a4fe4bc60f9e694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a4fe4bc60f9e694)]
    fn rust_7a4fe4bc60f9e694(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a4fe4bc60f9e694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a4fe4bc60f9e694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A4FE4BC60F9E694,
        GROUP_NAME,
        "count_rust_readme_md_7a4fe4bc60f9e694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a4fe4bc60f9e694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a4fe4bc60f9e694)]
    fn reference_7a4fe4bc60f9e694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a4fe4bc60f9e694"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_805ff26726325c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_805FF26726325C84, GROUP_NAME, "count_rust_code_805ff26726325c84")]
    #[bench::empty(args = (0usize), setup = setup_rust_805ff26726325c84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_805ff26726325c84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_805ff26726325c84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_805ff26726325c84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_805ff26726325c84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_805ff26726325c84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_805ff26726325c84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_805ff26726325c84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_805ff26726325c84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_805ff26726325c84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_805ff26726325c84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_805ff26726325c84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_805ff26726325c84)]
    fn rust_805ff26726325c84(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_805ff26726325c84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_805ff26726325c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_805FF26726325C84,
        GROUP_NAME,
        "count_rust_code_805ff26726325c84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_805ff26726325c84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_805ff26726325c84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_805ff26726325c84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_805ff26726325c84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_805ff26726325c84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_805ff26726325c84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_805ff26726325c84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_805ff26726325c84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_805ff26726325c84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_805ff26726325c84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_805ff26726325c84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_805ff26726325c84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_805ff26726325c84)]
    fn reference_805ff26726325c84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_805ff26726325c84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96c8ce9a9c3a8459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96C8CE9A9C3A8459,
        GROUP_NAME,
        "count_rust_package_readme_md_96c8ce9a9c3a8459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96c8ce9a9c3a8459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96c8ce9a9c3a8459)]
    fn rust_96c8ce9a9c3a8459(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96c8ce9a9c3a8459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96c8ce9a9c3a8459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96C8CE9A9C3A8459,
        GROUP_NAME,
        "count_rust_package_readme_md_96c8ce9a9c3a8459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96c8ce9a9c3a8459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96c8ce9a9c3a8459)]
    fn reference_96c8ce9a9c3a8459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96c8ce9a9c3a8459"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dbd02e1e220e7c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DBD02E1E220E7C2,
        GROUP_NAME,
        "count_rust_tslcore_js_9dbd02e1e220e7c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dbd02e1e220e7c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dbd02e1e220e7c2)]
    fn rust_9dbd02e1e220e7c2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dbd02e1e220e7c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dbd02e1e220e7c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DBD02E1E220E7C2,
        GROUP_NAME,
        "count_rust_tslcore_js_9dbd02e1e220e7c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dbd02e1e220e7c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dbd02e1e220e7c2)]
    fn reference_9dbd02e1e220e7c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dbd02e1e220e7c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac60fb278b4716e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC60FB278B4716E9,
        GROUP_NAME,
        "count_rust_webworker_ac60fb278b4716e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac60fb278b4716e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac60fb278b4716e9)]
    fn rust_ac60fb278b4716e9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac60fb278b4716e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac60fb278b4716e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC60FB278B4716E9,
        GROUP_NAME,
        "count_rust_webworker_ac60fb278b4716e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac60fb278b4716e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac60fb278b4716e9)]
    fn reference_ac60fb278b4716e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac60fb278b4716e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b137eef0950b7393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B137EEF0950B7393, GROUP_NAME, "count_rust_web_b137eef0950b7393")]
    #[bench::empty(args = (0usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b137eef0950b7393)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b137eef0950b7393)]
    fn rust_b137eef0950b7393(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b137eef0950b7393"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b137eef0950b7393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B137EEF0950B7393,
        GROUP_NAME,
        "count_rust_web_b137eef0950b7393"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b137eef0950b7393)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b137eef0950b7393)]
    fn reference_b137eef0950b7393(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b137eef0950b7393"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db6d82aef57632ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DB6D82AEF57632EC, GROUP_NAME, "count_rust_astro_db6d82aef57632ec")]
    #[bench::empty(args = (0usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db6d82aef57632ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db6d82aef57632ec)]
    fn rust_db6d82aef57632ec(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db6d82aef57632ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db6d82aef57632ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB6D82AEF57632EC,
        GROUP_NAME,
        "count_rust_astro_db6d82aef57632ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db6d82aef57632ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db6d82aef57632ec)]
    fn reference_db6d82aef57632ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db6d82aef57632ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2626d05cbd989e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2626D05CBD989E4,
        GROUP_NAME,
        "count_rust_output_f2626d05cbd989e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2626d05cbd989e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2626d05cbd989e4)]
    fn rust_f2626d05cbd989e4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2626d05cbd989e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2626d05cbd989e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2626D05CBD989E4,
        GROUP_NAME,
        "count_rust_output_f2626d05cbd989e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2626d05cbd989e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2626d05cbd989e4)]
    fn reference_f2626d05cbd989e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2626d05cbd989e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f68dde43e946cf44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F68DDE43E946CF44,
        GROUP_NAME,
        "count_rust_metadata_f68dde43e946cf44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f68dde43e946cf44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f68dde43e946cf44)]
    fn rust_f68dde43e946cf44(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f68dde43e946cf44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f68dde43e946cf44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F68DDE43E946CF44,
        GROUP_NAME,
        "count_rust_metadata_f68dde43e946cf44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f68dde43e946cf44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f68dde43e946cf44)]
    fn reference_f68dde43e946cf44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f68dde43e946cf44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc35613dadb30d5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC35613DADB30D5E,
        GROUP_NAME,
        "count_javascript_html_b_cc35613dadb30d5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc35613dadb30d5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc35613dadb30d5e)]
    fn native_cc35613dadb30d5e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc35613dadb30d5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc35613dadb30d5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC35613DADB30D5E,
        GROUP_NAME,
        "count_rust_html_b_cc35613dadb30d5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc35613dadb30d5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc35613dadb30d5e)]
    fn rust_cc35613dadb30d5e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc35613dadb30d5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc35613dadb30d5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC35613DADB30D5E,
        GROUP_NAME,
        "count_rust_html_b_cc35613dadb30d5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc35613dadb30d5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc35613dadb30d5e)]
    fn reference_cc35613dadb30d5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc35613dadb30d5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ced2c266d60bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CED2C266D60BCF6,
        GROUP_NAME,
        "count_javascript_bhtml_4ced2c266d60bcf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ced2c266d60bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ced2c266d60bcf6)]
    fn native_4ced2c266d60bcf6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ced2c266d60bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ced2c266d60bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4CED2C266D60BCF6, GROUP_NAME, "count_rust_bhtml_4ced2c266d60bcf6")]
    #[bench::empty(args = (0usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ced2c266d60bcf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ced2c266d60bcf6)]
    fn rust_4ced2c266d60bcf6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ced2c266d60bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ced2c266d60bcf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CED2C266D60BCF6,
        GROUP_NAME,
        "count_rust_bhtml_4ced2c266d60bcf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ced2c266d60bcf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ced2c266d60bcf6)]
    fn reference_4ced2c266d60bcf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ced2c266d60bcf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab38513693c655a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB38513693C655A8,
        GROUP_NAME,
        "count_javascript_breflect_ab38513693c655a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab38513693c655a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab38513693c655a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab38513693c655a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab38513693c655a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab38513693c655a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab38513693c655a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab38513693c655a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab38513693c655a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab38513693c655a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab38513693c655a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab38513693c655a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab38513693c655a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab38513693c655a8)]
    fn native_ab38513693c655a8(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab38513693c655a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab38513693c655a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB38513693C655A8,
        GROUP_NAME,
        "count_rust_breflect_ab38513693c655a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab38513693c655a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab38513693c655a8)]
    fn rust_ab38513693c655a8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab38513693c655a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab38513693c655a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB38513693C655A8,
        GROUP_NAME,
        "count_rust_breflect_ab38513693c655a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab38513693c655a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab38513693c655a8)]
    fn reference_ab38513693c655a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab38513693c655a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca90b22b3a6840dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA90B22B3A6840DC,
        GROUP_NAME,
        "count_javascript_b_p_ca90b22b3a6840dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca90b22b3a6840dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca90b22b3a6840dc)]
    fn native_ca90b22b3a6840dc(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca90b22b3a6840dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca90b22b3a6840dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CA90B22B3A6840DC, GROUP_NAME, "count_rust_b_p_ca90b22b3a6840dc")]
    #[bench::empty(args = (0usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca90b22b3a6840dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca90b22b3a6840dc)]
    fn rust_ca90b22b3a6840dc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca90b22b3a6840dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca90b22b3a6840dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA90B22B3A6840DC,
        GROUP_NAME,
        "count_rust_b_p_ca90b22b3a6840dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca90b22b3a6840dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca90b22b3a6840dc)]
    fn reference_ca90b22b3a6840dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca90b22b3a6840dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1236d19b014c8ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1236D19B014C8EE7,
        GROUP_NAME,
        "count_javascript_bjson_b_1236d19b014c8ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1236d19b014c8ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1236d19b014c8ee7)]
    fn native_1236d19b014c8ee7(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1236d19b014c8ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1236d19b014c8ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1236D19B014C8EE7,
        GROUP_NAME,
        "count_rust_bjson_b_1236d19b014c8ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1236d19b014c8ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1236d19b014c8ee7)]
    fn rust_1236d19b014c8ee7(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1236d19b014c8ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1236d19b014c8ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1236D19B014C8EE7,
        GROUP_NAME,
        "count_rust_bjson_b_1236d19b014c8ee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1236d19b014c8ee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1236d19b014c8ee7)]
    fn reference_1236d19b014c8ee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1236d19b014c8ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37a72de761e348af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37A72DE761E348AF,
        GROUP_NAME,
        "count_javascript_bshowlinemods_b_37a72de761e348af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37a72de761e348af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37a72de761e348af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37a72de761e348af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37a72de761e348af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37a72de761e348af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37a72de761e348af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37a72de761e348af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37a72de761e348af)]
    #[bench::space_run(args = (8usize), setup = setup_native_37a72de761e348af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37a72de761e348af)]
    #[bench::alternating(args = (10usize), setup = setup_native_37a72de761e348af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37a72de761e348af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37a72de761e348af)]
    fn native_37a72de761e348af(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37a72de761e348af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37a72de761e348af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37A72DE761E348AF,
        GROUP_NAME,
        "count_rust_bshowlinemods_b_37a72de761e348af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37a72de761e348af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37a72de761e348af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37a72de761e348af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37a72de761e348af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37a72de761e348af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37a72de761e348af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37a72de761e348af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37a72de761e348af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37a72de761e348af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37a72de761e348af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37a72de761e348af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37a72de761e348af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37a72de761e348af)]
    fn rust_37a72de761e348af(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37a72de761e348af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37a72de761e348af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37A72DE761E348AF,
        GROUP_NAME,
        "count_rust_bshowlinemods_b_37a72de761e348af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37a72de761e348af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37a72de761e348af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37a72de761e348af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37a72de761e348af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37a72de761e348af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37a72de761e348af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37a72de761e348af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37a72de761e348af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37a72de761e348af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37a72de761e348af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37a72de761e348af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37a72de761e348af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37a72de761e348af)]
    fn reference_37a72de761e348af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37a72de761e348af"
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
                criterion::BenchmarkId::new(RUST_CD16F61EE0D47FAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd16f61ee0d47fae(regime);
                    bencher.iter(|| rust_cd16f61ee0d47fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD16F61EE0D47FAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd16f61ee0d47fae(regime);
                    bencher.iter(|| reference_cd16f61ee0d47fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD17451EE0D505EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd17451ee0d505eb(regime);
                    bencher.iter(|| rust_cd17451ee0d505eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD17451EE0D505EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd17451ee0d505eb(regime);
                    bencher.iter(|| reference_cd17451ee0d505eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3B52032F332513C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3b52032f332513c(regime);
                    bencher.iter(|| rust_d3b52032f332513c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3B52032F332513C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3b52032f332513c(regime);
                    bencher.iter(|| reference_d3b52032f332513c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5BC113FA84910F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5bc113fa84910f6(regime);
                    bencher.iter(|| rust_d5bc113fa84910f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5BC113FA84910F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5bc113fa84910f6(regime);
                    bencher.iter(|| reference_d5bc113fa84910f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6C0F1A5CD77559C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6c0f1a5cd77559c(regime);
                    bencher.iter(|| rust_d6c0f1a5cd77559c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6C0F1A5CD77559C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6c0f1a5cd77559c(regime);
                    bencher.iter(|| reference_d6c0f1a5cd77559c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E286AC3C639A9C66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e286ac3c639a9c66(regime);
                    bencher.iter(|| rust_e286ac3c639a9c66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E286AC3C639A9C66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e286ac3c639a9c66(regime);
                    bencher.iter(|| reference_e286ac3c639a9c66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3CD3D75453B387B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3cd3d75453b387b(regime);
                    bencher.iter(|| rust_e3cd3d75453b387b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3CD3D75453B387B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3cd3d75453b387b(regime);
                    bencher.iter(|| reference_e3cd3d75453b387b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8A4193867C19620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8a4193867c19620(regime);
                    bencher.iter(|| rust_e8a4193867c19620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8A4193867C19620.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8a4193867c19620(regime);
                    bencher.iter(|| reference_e8a4193867c19620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA9E0D70E450A838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea9e0d70e450a838(regime);
                    bencher.iter(|| rust_ea9e0d70e450a838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA9E0D70E450A838.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea9e0d70e450a838(regime);
                    bencher.iter(|| reference_ea9e0d70e450a838(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFC246F0EEAEFCDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efc246f0eeaefcdf(regime);
                    bencher.iter(|| rust_efc246f0eeaefcdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFC246F0EEAEFCDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efc246f0eeaefcdf(regime);
                    bencher.iter(|| reference_efc246f0eeaefcdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F090F74B7AFB0AE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f090f74b7afb0ae9(regime);
                    bencher.iter(|| rust_f090f74b7afb0ae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F090F74B7AFB0AE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f090f74b7afb0ae9(regime);
                    bencher.iter(|| reference_f090f74b7afb0ae9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6B7496D04BC5C9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6b7496d04bc5c9b(regime);
                    bencher.iter(|| rust_f6b7496d04bc5c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6B7496D04BC5C9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6b7496d04bc5c9b(regime);
                    bencher.iter(|| reference_f6b7496d04bc5c9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC1E63348B534718.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc1e63348b534718(regime);
                    bencher.iter(|| rust_fc1e63348b534718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC1E63348B534718.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc1e63348b534718(regime);
                    bencher.iter(|| reference_fc1e63348b534718(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02A54470A06A591B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02a54470a06a591b(regime);
                    bencher.iter(|| rust_02a54470a06a591b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02A54470A06A591B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02a54470a06a591b(regime);
                    bencher.iter(|| reference_02a54470a06a591b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D424D861D9AF5B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d424d861d9af5b1(regime);
                    bencher.iter(|| rust_0d424d861d9af5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D424D861D9AF5B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d424d861d9af5b1(regime);
                    bencher.iter(|| reference_0d424d861d9af5b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A0DBEF4682E7C36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a0dbef4682e7c36(regime);
                    bencher.iter(|| rust_1a0dbef4682e7c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A0DBEF4682E7C36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a0dbef4682e7c36(regime);
                    bencher.iter(|| reference_1a0dbef4682e7c36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B1A9FC8A4D9A52F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b1a9fc8a4d9a52f(regime);
                    bencher.iter(|| rust_1b1a9fc8a4d9a52f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B1A9FC8A4D9A52F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b1a9fc8a4d9a52f(regime);
                    bencher.iter(|| reference_1b1a9fc8a4d9a52f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A4FE4BC60F9E694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a4fe4bc60f9e694(regime);
                    bencher.iter(|| rust_7a4fe4bc60f9e694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A4FE4BC60F9E694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a4fe4bc60f9e694(regime);
                    bencher.iter(|| reference_7a4fe4bc60f9e694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_805FF26726325C84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_805ff26726325c84(regime);
                    bencher.iter(|| rust_805ff26726325c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_805FF26726325C84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_805ff26726325c84(regime);
                    bencher.iter(|| reference_805ff26726325c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96C8CE9A9C3A8459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96c8ce9a9c3a8459(regime);
                    bencher.iter(|| rust_96c8ce9a9c3a8459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96C8CE9A9C3A8459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96c8ce9a9c3a8459(regime);
                    bencher.iter(|| reference_96c8ce9a9c3a8459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DBD02E1E220E7C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dbd02e1e220e7c2(regime);
                    bencher.iter(|| rust_9dbd02e1e220e7c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DBD02E1E220E7C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dbd02e1e220e7c2(regime);
                    bencher.iter(|| reference_9dbd02e1e220e7c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC60FB278B4716E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac60fb278b4716e9(regime);
                    bencher.iter(|| rust_ac60fb278b4716e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC60FB278B4716E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac60fb278b4716e9(regime);
                    bencher.iter(|| reference_ac60fb278b4716e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B137EEF0950B7393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b137eef0950b7393(regime);
                    bencher.iter(|| rust_b137eef0950b7393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B137EEF0950B7393.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b137eef0950b7393(regime);
                    bencher.iter(|| reference_b137eef0950b7393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB6D82AEF57632EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db6d82aef57632ec(regime);
                    bencher.iter(|| rust_db6d82aef57632ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB6D82AEF57632EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db6d82aef57632ec(regime);
                    bencher.iter(|| reference_db6d82aef57632ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2626D05CBD989E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2626d05cbd989e4(regime);
                    bencher.iter(|| rust_f2626d05cbd989e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2626D05CBD989E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2626d05cbd989e4(regime);
                    bencher.iter(|| reference_f2626d05cbd989e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F68DDE43E946CF44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f68dde43e946cf44(regime);
                    bencher.iter(|| rust_f68dde43e946cf44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F68DDE43E946CF44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f68dde43e946cf44(regime);
                    bencher.iter(|| reference_f68dde43e946cf44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC35613DADB30D5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc35613dadb30d5e(regime);
                    bencher.iter(|| native_cc35613dadb30d5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC35613DADB30D5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc35613dadb30d5e(regime);
                    bencher.iter(|| rust_cc35613dadb30d5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC35613DADB30D5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc35613dadb30d5e(regime);
                    bencher.iter(|| reference_cc35613dadb30d5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CED2C266D60BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ced2c266d60bcf6(regime);
                    bencher.iter(|| native_4ced2c266d60bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CED2C266D60BCF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ced2c266d60bcf6(regime);
                    bencher.iter(|| rust_4ced2c266d60bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CED2C266D60BCF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ced2c266d60bcf6(regime);
                    bencher.iter(|| reference_4ced2c266d60bcf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB38513693C655A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab38513693c655a8(regime);
                    bencher.iter(|| native_ab38513693c655a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB38513693C655A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab38513693c655a8(regime);
                    bencher.iter(|| rust_ab38513693c655a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB38513693C655A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab38513693c655a8(regime);
                    bencher.iter(|| reference_ab38513693c655a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA90B22B3A6840DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca90b22b3a6840dc(regime);
                    bencher.iter(|| native_ca90b22b3a6840dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA90B22B3A6840DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca90b22b3a6840dc(regime);
                    bencher.iter(|| rust_ca90b22b3a6840dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA90B22B3A6840DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca90b22b3a6840dc(regime);
                    bencher.iter(|| reference_ca90b22b3a6840dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1236D19B014C8EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1236d19b014c8ee7(regime);
                    bencher.iter(|| native_1236d19b014c8ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1236D19B014C8EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1236d19b014c8ee7(regime);
                    bencher.iter(|| rust_1236d19b014c8ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1236D19B014C8EE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1236d19b014c8ee7(regime);
                    bencher.iter(|| reference_1236d19b014c8ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37A72DE761E348AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37a72de761e348af(regime);
                    bencher.iter(|| native_37a72de761e348af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37A72DE761E348AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37a72de761e348af(regime);
                    bencher.iter(|| rust_37a72de761e348af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37A72DE761E348AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37a72de761e348af(regime);
                    bencher.iter(|| reference_37a72de761e348af(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_CD16F61EE0D47FAE , REFERENCE_CD16F61EE0D47FAE , RUST_CD17451EE0D505EB , REFERENCE_CD17451EE0D505EB , RUST_D3B52032F332513C , REFERENCE_D3B52032F332513C , RUST_D5BC113FA84910F6 , REFERENCE_D5BC113FA84910F6 , RUST_D6C0F1A5CD77559C , REFERENCE_D6C0F1A5CD77559C , RUST_E286AC3C639A9C66 , REFERENCE_E286AC3C639A9C66 , RUST_E3CD3D75453B387B , REFERENCE_E3CD3D75453B387B , RUST_E8A4193867C19620 , REFERENCE_E8A4193867C19620 , RUST_EA9E0D70E450A838 , REFERENCE_EA9E0D70E450A838 , RUST_EFC246F0EEAEFCDF , REFERENCE_EFC246F0EEAEFCDF , RUST_F090F74B7AFB0AE9 , REFERENCE_F090F74B7AFB0AE9 , RUST_F6B7496D04BC5C9B , REFERENCE_F6B7496D04BC5C9B , RUST_FC1E63348B534718 , REFERENCE_FC1E63348B534718 , RUST_02A54470A06A591B , REFERENCE_02A54470A06A591B , RUST_0D424D861D9AF5B1 , REFERENCE_0D424D861D9AF5B1 , RUST_1A0DBEF4682E7C36 , REFERENCE_1A0DBEF4682E7C36 , RUST_1B1A9FC8A4D9A52F , REFERENCE_1B1A9FC8A4D9A52F , RUST_7A4FE4BC60F9E694 , REFERENCE_7A4FE4BC60F9E694 , RUST_805FF26726325C84 , REFERENCE_805FF26726325C84 , RUST_96C8CE9A9C3A8459 , REFERENCE_96C8CE9A9C3A8459 , RUST_9DBD02E1E220E7C2 , REFERENCE_9DBD02E1E220E7C2 , RUST_AC60FB278B4716E9 , REFERENCE_AC60FB278B4716E9 , RUST_B137EEF0950B7393 , REFERENCE_B137EEF0950B7393 , RUST_DB6D82AEF57632EC , REFERENCE_DB6D82AEF57632EC , RUST_F2626D05CBD989E4 , REFERENCE_F2626D05CBD989E4 , RUST_F68DDE43E946CF44 , REFERENCE_F68DDE43E946CF44 , NATIVE_CC35613DADB30D5E , RUST_CC35613DADB30D5E , REFERENCE_CC35613DADB30D5E , NATIVE_4CED2C266D60BCF6 , RUST_4CED2C266D60BCF6 , REFERENCE_4CED2C266D60BCF6 , NATIVE_AB38513693C655A8 , RUST_AB38513693C655A8 , REFERENCE_AB38513693C655A8 , NATIVE_CA90B22B3A6840DC , RUST_CA90B22B3A6840DC , REFERENCE_CA90B22B3A6840DC , NATIVE_1236D19B014C8EE7 , RUST_1236D19B014C8EE7 , REFERENCE_1236D19B014C8EE7 , NATIVE_37A72DE761E348AF , RUST_37A72DE761E348AF , REFERENCE_37A72DE761E348AF] , } , } ,);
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
