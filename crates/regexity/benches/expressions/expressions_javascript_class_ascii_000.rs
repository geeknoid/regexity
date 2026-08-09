//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_000";
regexity::regex!(Native0, "([A-Z])", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([A-Z])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([|!])", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([|!])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(`|\\$|\\\\)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(`|\\$|\\\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([<>])", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([<>])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "([\"\\\\])", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "([\"\\\\])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([A-Z])([A-Z][a-z])", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([A-Z])([A-Z][a-z])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([a-z])([A-Z])", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([a-z])([A-Z])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([a-z0-9])([A-Z])", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([a-z0-9])([A-Z])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[-_]([a-z])", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[-_]([a-z])", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[?&]commonjs-proxy", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[?&]commonjs-proxy", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[\\\\/]node_modules[\\\\/]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[\\\\/]node_modules[\\\\/]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "['\"]\\$\\$server-islands-name-map\\$\\$['\"]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "['\"]\\$\\$server-islands-name-map\\$\\$['\"]",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "['\"]tailwindcss['\"]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "['\"]tailwindcss['\"]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "['\"]tailwindcss\\/preflight['\"]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "['\"]tailwindcss\\/preflight['\"]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "['\"]\\$\\$server-islands-map\\$\\$['\"]",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "['\"]\\$\\$server-islands-map\\$\\$['\"]",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[\\\\/]testdata[\\\\/]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\\\\/]testdata[\\\\/]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "vec([2-4])", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "vec([2-4])", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "h([0-6])", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "h([0-6])", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\.\\.(\\/|\\\\)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\.\\.(\\/|\\\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "%([%sdifoOc])", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "%([%sdifoOc])", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "%([a-zA-Z%])", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "%([a-zA-Z%])", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "-([a-z])", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "-([a-z])", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\\\[\\n\\r\\f]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\\\[\\n\\r\\f]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "%[A-Z]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "%[A-Z]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\\\[89]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\\\[89]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "%[#Odfijops]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "%[#Odfijops]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\/[/*]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\/[/*]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "%[sdjifoOc%]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "%[sdjifoOc%]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.well-known[\\\\+/]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.well-known[\\\\+/]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "%[a-zA-Z%]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "%[a-zA-Z%]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\\\[bdsw]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\\\[bdsw]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "[ -,\\.\\/:-@\\[-\\^`\\{-~]",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[ -,\\.\\/:-@\\[-\\^`\\{-~]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2360usize,
        id: "3964dd0f1954a6d6",
        pattern: "([A-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/cmd-list.js",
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
        index: 2576usize,
        id: "67c377b1f20ed691",
        pattern: "([|!])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/identifier.js",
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
        index: 2993usize,
        id: "7187a273a807b4ac",
        pattern: "(`|\\$|\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-core/src/codegen.ts",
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
        index: 2351usize,
        id: "d9f08e9ca49b0e8c",
        pattern: "([<>])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 2283usize,
        id: "e24fdfa0d37e5b4c",
        pattern: "([\"\\\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/exec/lifecycle/src/index.ts",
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
        index: 2363usize,
        id: "6e629551693bc679",
        pattern: "([A-Z])([A-Z][a-z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 2562usize,
        id: "a390ac0123f21a27",
        pattern: "([a-z])([A-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/allow-scripts-cmd.js",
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
        index: 2541usize,
        id: "fc8fcb3b7e38479d",
        pattern: "([a-z0-9])([A-Z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 5445usize,
        id: "d7e88ef47bc5c022",
        pattern: "[-_]([a-z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/server.ts",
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
        index: 5557usize,
        id: "b65c97fe9da463e1",
        pattern: "[?&]commonjs-proxy",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 5663usize,
        id: "3ae5e9d179267295",
        pattern: "[\\\\/]node_modules[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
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
        index: 5380usize,
        id: "68ce143d56c9df8a",
        pattern: "['\"]\\$\\$server-islands-name-map\\$\\$['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/server-islands/vite-plugin-server-islands.ts",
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
        index: 5382usize,
        id: "69161e7813fcd836",
        pattern: "['\"]tailwindcss['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-preflight.ts",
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
        index: 5384usize,
        id: "76a0311e6533e3e0",
        pattern: "['\"]tailwindcss\\/preflight['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/migrate-preflight.ts",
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
        index: 5379usize,
        id: "b8e144733c3ad6e6",
        pattern: "['\"]\\$\\$server-islands-map\\$\\$['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/server-islands/vite-plugin-server-islands.ts",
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
        index: 5664usize,
        id: "e84082ca64ded0a7",
        pattern: "[\\\\/]testdata[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 13881usize,
        id: "09e34f925a53e751",
        pattern: "vec([2-4])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeBuilder.js",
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
        index: 13343usize,
        id: "17919fd53083e823",
        pattern: "h([0-6])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/markdown/remark/src/rehype-collect-headings.ts",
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
        index: 6700usize,
        id: "1ea47a726bb733f1",
        pattern: "\\.\\.(\\/|\\\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/namers/default/src/DefaultNamer.js",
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
        index: 356usize,
        id: "72a801ba7c1c7415",
        pattern: "%([%sdifoOc])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/consoleTab.tsx",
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
        index: 367usize,
        id: "762d50471f4692b2",
        pattern: "%([a-zA-Z%])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 3300usize,
        id: "79609e285c5ed785",
        pattern: "-([a-z])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/core/camelCase.js",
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
        index: 7516usize,
        id: "21580df7e2393707",
        pattern: "\\\\[\\n\\r\\f]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 398usize,
        id: "3326adc52b8384fe",
        pattern: "%[A-Z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/babel.js",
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
        index: 7515usize,
        id: "4b8008e3e72b7530",
        pattern: "\\\\[89]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-nonoctal-decimal-escape.js",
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
        index: 391usize,
        id: "631bf60cc7582881",
        pattern: "%[#Odfijops]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-each/src/table/array.ts",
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
        index: 6843usize,
        id: "6da7de1154ea8813",
        pattern: "\\/[/*]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parse/parse-selector.js",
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
        index: 402usize,
        id: "88c7bc97fa8400cc",
        pattern: "%[sdjifoOc%]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/shared/forwardConsole.ts",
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
        index: 6786usize,
        id: "98d21e21069d72eb",
        pattern: "\\.well-known[\\\\+/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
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
        index: 401usize,
        id: "f9b362efb8ab0727",
        pattern: "%[a-zA-Z%]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/socketio/socket.io/blob/ae7fb46e08c5ed964b4a1ea8b1703e816511598e/packages/socket.io/client-dist/socket.io.js",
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
        index: 7520usize,
        id: "fdb4f33e17054aa1",
        pattern: "\\\\[bdsw]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 5290usize,
        id: "00625ef44ec17c9e",
        pattern: "[ -,\\.\\/:-@\\[-\\^`\\{-~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/cssesc.ts",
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
    fn setup_rust_3964dd0f1954a6d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3964DD0F1954A6D6, GROUP_NAME, "count_rust_a_z_3964dd0f1954a6d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3964dd0f1954a6d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3964dd0f1954a6d6)]
    fn rust_3964dd0f1954a6d6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3964dd0f1954a6d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3964dd0f1954a6d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3964DD0F1954A6D6,
        GROUP_NAME,
        "count_rust_a_z_3964dd0f1954a6d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3964dd0f1954a6d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3964dd0f1954a6d6)]
    fn reference_3964dd0f1954a6d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3964dd0f1954a6d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67c377b1f20ed691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67C377B1F20ED691,
        GROUP_NAME,
        "count_rust_pattern_67c377b1f20ed691"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67c377b1f20ed691)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67c377b1f20ed691)]
    fn rust_67c377b1f20ed691(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67c377b1f20ed691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67c377b1f20ed691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67C377B1F20ED691,
        GROUP_NAME,
        "count_rust_pattern_67c377b1f20ed691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67c377b1f20ed691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67c377b1f20ed691)]
    fn reference_67c377b1f20ed691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67c377b1f20ed691"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7187a273a807b4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7187A273A807B4AC,
        GROUP_NAME,
        "count_rust_pattern_7187a273a807b4ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7187a273a807b4ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7187a273a807b4ac)]
    fn rust_7187a273a807b4ac(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7187a273a807b4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7187a273a807b4ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7187A273A807B4AC,
        GROUP_NAME,
        "count_rust_pattern_7187a273a807b4ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7187a273a807b4ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7187a273a807b4ac)]
    fn reference_7187a273a807b4ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7187a273a807b4ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9f08e9ca49b0e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9F08E9CA49B0E8C,
        GROUP_NAME,
        "count_rust_pattern_d9f08e9ca49b0e8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9f08e9ca49b0e8c)]
    fn rust_d9f08e9ca49b0e8c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9f08e9ca49b0e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9f08e9ca49b0e8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9F08E9CA49B0E8C,
        GROUP_NAME,
        "count_rust_pattern_d9f08e9ca49b0e8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9f08e9ca49b0e8c)]
    fn reference_d9f08e9ca49b0e8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9f08e9ca49b0e8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e24fdfa0d37e5b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E24FDFA0D37E5B4C,
        GROUP_NAME,
        "count_rust_pattern_e24fdfa0d37e5b4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e24fdfa0d37e5b4c)]
    fn rust_e24fdfa0d37e5b4c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e24fdfa0d37e5b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e24fdfa0d37e5b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E24FDFA0D37E5B4C,
        GROUP_NAME,
        "count_rust_pattern_e24fdfa0d37e5b4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e24fdfa0d37e5b4c)]
    fn reference_e24fdfa0d37e5b4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e24fdfa0d37e5b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e629551693bc679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E629551693BC679,
        GROUP_NAME,
        "count_rust_a_z_a_z_6e629551693bc679"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e629551693bc679)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e629551693bc679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e629551693bc679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e629551693bc679)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e629551693bc679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e629551693bc679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e629551693bc679)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e629551693bc679)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e629551693bc679)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e629551693bc679)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e629551693bc679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e629551693bc679)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e629551693bc679)]
    fn rust_6e629551693bc679(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e629551693bc679"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e629551693bc679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E629551693BC679,
        GROUP_NAME,
        "count_rust_a_z_a_z_6e629551693bc679"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e629551693bc679)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e629551693bc679)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e629551693bc679)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e629551693bc679)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e629551693bc679)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e629551693bc679)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e629551693bc679)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e629551693bc679)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e629551693bc679)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e629551693bc679)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e629551693bc679)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e629551693bc679)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e629551693bc679)]
    fn reference_6e629551693bc679(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e629551693bc679"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a390ac0123f21a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A390AC0123F21A27,
        GROUP_NAME,
        "count_rust_a_z_a_z_a390ac0123f21a27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a390ac0123f21a27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a390ac0123f21a27)]
    fn rust_a390ac0123f21a27(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a390ac0123f21a27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a390ac0123f21a27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A390AC0123F21A27,
        GROUP_NAME,
        "count_rust_a_z_a_z_a390ac0123f21a27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a390ac0123f21a27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a390ac0123f21a27)]
    fn reference_a390ac0123f21a27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a390ac0123f21a27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc8fcb3b7e38479d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC8FCB3B7E38479D,
        GROUP_NAME,
        "count_rust_a_z0_9_a_fc8fcb3b7e38479d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc8fcb3b7e38479d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc8fcb3b7e38479d)]
    fn rust_fc8fcb3b7e38479d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc8fcb3b7e38479d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc8fcb3b7e38479d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC8FCB3B7E38479D,
        GROUP_NAME,
        "count_rust_a_z0_9_a_fc8fcb3b7e38479d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc8fcb3b7e38479d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc8fcb3b7e38479d)]
    fn reference_fc8fcb3b7e38479d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc8fcb3b7e38479d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7e88ef47bc5c022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7E88EF47BC5C022, GROUP_NAME, "count_rust_a_z_d7e88ef47bc5c022")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7e88ef47bc5c022)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7e88ef47bc5c022)]
    fn rust_d7e88ef47bc5c022(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7e88ef47bc5c022"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7e88ef47bc5c022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7E88EF47BC5C022,
        GROUP_NAME,
        "count_rust_a_z_d7e88ef47bc5c022"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7e88ef47bc5c022)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7e88ef47bc5c022)]
    fn reference_d7e88ef47bc5c022(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7e88ef47bc5c022"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b65c97fe9da463e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B65C97FE9DA463E1,
        GROUP_NAME,
        "count_rust_commonjs_proxy_b65c97fe9da463e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b65c97fe9da463e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b65c97fe9da463e1)]
    fn rust_b65c97fe9da463e1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b65c97fe9da463e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b65c97fe9da463e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B65C97FE9DA463E1,
        GROUP_NAME,
        "count_rust_commonjs_proxy_b65c97fe9da463e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b65c97fe9da463e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b65c97fe9da463e1)]
    fn reference_b65c97fe9da463e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b65c97fe9da463e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ae5e9d179267295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AE5E9D179267295,
        GROUP_NAME,
        "count_rust_node_modules_3ae5e9d179267295"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ae5e9d179267295)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ae5e9d179267295)]
    fn rust_3ae5e9d179267295(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ae5e9d179267295"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ae5e9d179267295(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AE5E9D179267295,
        GROUP_NAME,
        "count_rust_node_modules_3ae5e9d179267295"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ae5e9d179267295)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ae5e9d179267295)]
    fn reference_3ae5e9d179267295(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ae5e9d179267295"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_68ce143d56c9df8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_68CE143D56C9DF8A,
        GROUP_NAME,
        "count_rust_server_islands_name_map_68ce143d56c9df8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_68ce143d56c9df8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_68ce143d56c9df8a)]
    fn rust_68ce143d56c9df8a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_68ce143d56c9df8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_68ce143d56c9df8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_68CE143D56C9DF8A,
        GROUP_NAME,
        "count_rust_server_islands_name_map_68ce143d56c9df8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_68ce143d56c9df8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_68ce143d56c9df8a)]
    fn reference_68ce143d56c9df8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_68ce143d56c9df8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69161e7813fcd836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69161E7813FCD836,
        GROUP_NAME,
        "count_rust_tailwindcss_69161e7813fcd836"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69161e7813fcd836)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69161e7813fcd836)]
    fn rust_69161e7813fcd836(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69161e7813fcd836"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69161e7813fcd836(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69161E7813FCD836,
        GROUP_NAME,
        "count_rust_tailwindcss_69161e7813fcd836"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69161e7813fcd836)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69161e7813fcd836)]
    fn reference_69161e7813fcd836(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69161e7813fcd836"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76a0311e6533e3e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76A0311E6533E3E0,
        GROUP_NAME,
        "count_rust_tailwindcss_preflight_76a0311e6533e3e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76a0311e6533e3e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76a0311e6533e3e0)]
    fn rust_76a0311e6533e3e0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76a0311e6533e3e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76a0311e6533e3e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76A0311E6533E3E0,
        GROUP_NAME,
        "count_rust_tailwindcss_preflight_76a0311e6533e3e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76a0311e6533e3e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76a0311e6533e3e0)]
    fn reference_76a0311e6533e3e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76a0311e6533e3e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8e144733c3ad6e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8E144733C3AD6E6,
        GROUP_NAME,
        "count_rust_server_islands_map_b8e144733c3ad6e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8e144733c3ad6e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8e144733c3ad6e6)]
    fn rust_b8e144733c3ad6e6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8e144733c3ad6e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8e144733c3ad6e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8E144733C3AD6E6,
        GROUP_NAME,
        "count_rust_server_islands_map_b8e144733c3ad6e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8e144733c3ad6e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8e144733c3ad6e6)]
    fn reference_b8e144733c3ad6e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8e144733c3ad6e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e84082ca64ded0a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E84082CA64DED0A7,
        GROUP_NAME,
        "count_rust_testdata_e84082ca64ded0a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e84082ca64ded0a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e84082ca64ded0a7)]
    fn rust_e84082ca64ded0a7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e84082ca64ded0a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e84082ca64ded0a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E84082CA64DED0A7,
        GROUP_NAME,
        "count_rust_testdata_e84082ca64ded0a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e84082ca64ded0a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e84082ca64ded0a7)]
    fn reference_e84082ca64ded0a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e84082ca64ded0a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09e34f925a53e751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09E34F925A53E751,
        GROUP_NAME,
        "count_rust_vec_2_4_09e34f925a53e751"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09e34f925a53e751)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09e34f925a53e751)]
    fn rust_09e34f925a53e751(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09e34f925a53e751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09e34f925a53e751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09E34F925A53E751,
        GROUP_NAME,
        "count_rust_vec_2_4_09e34f925a53e751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09e34f925a53e751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09e34f925a53e751)]
    fn reference_09e34f925a53e751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09e34f925a53e751"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17919fd53083e823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_17919FD53083E823, GROUP_NAME, "count_rust_h_0_6_17919fd53083e823")]
    #[bench::empty(args = (0usize), setup = setup_rust_17919fd53083e823)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17919fd53083e823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17919fd53083e823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17919fd53083e823)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17919fd53083e823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17919fd53083e823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17919fd53083e823)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17919fd53083e823)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17919fd53083e823)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17919fd53083e823)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17919fd53083e823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17919fd53083e823)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17919fd53083e823)]
    fn rust_17919fd53083e823(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17919fd53083e823"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17919fd53083e823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17919FD53083E823,
        GROUP_NAME,
        "count_rust_h_0_6_17919fd53083e823"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17919fd53083e823)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17919fd53083e823)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17919fd53083e823)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17919fd53083e823)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17919fd53083e823)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17919fd53083e823)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17919fd53083e823)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17919fd53083e823)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17919fd53083e823)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17919fd53083e823)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17919fd53083e823)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17919fd53083e823)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17919fd53083e823)]
    fn reference_17919fd53083e823(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17919fd53083e823"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ea47a726bb733f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EA47A726BB733F1,
        GROUP_NAME,
        "count_rust_pattern_1ea47a726bb733f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ea47a726bb733f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ea47a726bb733f1)]
    fn rust_1ea47a726bb733f1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ea47a726bb733f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ea47a726bb733f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EA47A726BB733F1,
        GROUP_NAME,
        "count_rust_pattern_1ea47a726bb733f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ea47a726bb733f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ea47a726bb733f1)]
    fn reference_1ea47a726bb733f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ea47a726bb733f1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72a801ba7c1c7415(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72A801BA7C1C7415,
        GROUP_NAME,
        "count_rust_sdifooc_72a801ba7c1c7415"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72a801ba7c1c7415)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72a801ba7c1c7415)]
    fn rust_72a801ba7c1c7415(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72a801ba7c1c7415"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72a801ba7c1c7415(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72A801BA7C1C7415,
        GROUP_NAME,
        "count_rust_sdifooc_72a801ba7c1c7415"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72a801ba7c1c7415)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72a801ba7c1c7415)]
    fn reference_72a801ba7c1c7415(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72a801ba7c1c7415"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_762d50471f4692b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_762D50471F4692B2,
        GROUP_NAME,
        "count_rust_a_za_z_762d50471f4692b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_762d50471f4692b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_762d50471f4692b2)]
    fn rust_762d50471f4692b2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_762d50471f4692b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_762d50471f4692b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_762D50471F4692B2,
        GROUP_NAME,
        "count_rust_a_za_z_762d50471f4692b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_762d50471f4692b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_762d50471f4692b2)]
    fn reference_762d50471f4692b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_762d50471f4692b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79609e285c5ed785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79609E285C5ED785, GROUP_NAME, "count_rust_a_z_79609e285c5ed785")]
    #[bench::empty(args = (0usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79609e285c5ed785)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79609e285c5ed785)]
    fn rust_79609e285c5ed785(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79609e285c5ed785"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79609e285c5ed785(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79609E285C5ED785,
        GROUP_NAME,
        "count_rust_a_z_79609e285c5ed785"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79609e285c5ed785)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79609e285c5ed785)]
    fn reference_79609e285c5ed785(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79609e285c5ed785"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21580df7e2393707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_21580DF7E2393707, GROUP_NAME, "count_rust_n_r_f_21580df7e2393707")]
    #[bench::empty(args = (0usize), setup = setup_rust_21580df7e2393707)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21580df7e2393707)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21580df7e2393707)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21580df7e2393707)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21580df7e2393707)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21580df7e2393707)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21580df7e2393707)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21580df7e2393707)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21580df7e2393707)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21580df7e2393707)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21580df7e2393707)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21580df7e2393707)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21580df7e2393707)]
    fn rust_21580df7e2393707(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21580df7e2393707"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21580df7e2393707(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21580DF7E2393707,
        GROUP_NAME,
        "count_rust_n_r_f_21580df7e2393707"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21580df7e2393707)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21580df7e2393707)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21580df7e2393707)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21580df7e2393707)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21580df7e2393707)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21580df7e2393707)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21580df7e2393707)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21580df7e2393707)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21580df7e2393707)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21580df7e2393707)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21580df7e2393707)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21580df7e2393707)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21580df7e2393707)]
    fn reference_21580df7e2393707(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21580df7e2393707"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3326adc52b8384fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3326ADC52B8384FE, GROUP_NAME, "count_rust_a_z_3326adc52b8384fe")]
    #[bench::empty(args = (0usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3326adc52b8384fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3326adc52b8384fe)]
    fn rust_3326adc52b8384fe(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3326adc52b8384fe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3326adc52b8384fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3326ADC52B8384FE,
        GROUP_NAME,
        "count_rust_a_z_3326adc52b8384fe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3326adc52b8384fe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3326adc52b8384fe)]
    fn reference_3326adc52b8384fe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3326adc52b8384fe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b8008e3e72b7530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B8008E3E72B7530, GROUP_NAME, "count_rust_89_4b8008e3e72b7530")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b8008e3e72b7530)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b8008e3e72b7530)]
    fn rust_4b8008e3e72b7530(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b8008e3e72b7530"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b8008e3e72b7530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B8008E3E72B7530,
        GROUP_NAME,
        "count_rust_89_4b8008e3e72b7530"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b8008e3e72b7530)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b8008e3e72b7530)]
    fn reference_4b8008e3e72b7530(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b8008e3e72b7530"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_631bf60cc7582881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_631BF60CC7582881,
        GROUP_NAME,
        "count_rust_odfijops_631bf60cc7582881"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::space_run(args = (8usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::alternating(args = (10usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_631bf60cc7582881)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_631bf60cc7582881)]
    fn rust_631bf60cc7582881(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_631bf60cc7582881"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_631bf60cc7582881(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_631BF60CC7582881,
        GROUP_NAME,
        "count_rust_odfijops_631bf60cc7582881"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_631bf60cc7582881)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_631bf60cc7582881)]
    fn reference_631bf60cc7582881(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_631bf60cc7582881"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6da7de1154ea8813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DA7DE1154EA8813,
        GROUP_NAME,
        "count_rust_pattern_6da7de1154ea8813"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6da7de1154ea8813)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6da7de1154ea8813)]
    fn rust_6da7de1154ea8813(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6da7de1154ea8813"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6da7de1154ea8813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DA7DE1154EA8813,
        GROUP_NAME,
        "count_rust_pattern_6da7de1154ea8813"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6da7de1154ea8813)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6da7de1154ea8813)]
    fn reference_6da7de1154ea8813(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6da7de1154ea8813"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88c7bc97fa8400cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88C7BC97FA8400CC,
        GROUP_NAME,
        "count_rust_sdjifooc_88c7bc97fa8400cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88c7bc97fa8400cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88c7bc97fa8400cc)]
    fn rust_88c7bc97fa8400cc(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88c7bc97fa8400cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88c7bc97fa8400cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88C7BC97FA8400CC,
        GROUP_NAME,
        "count_rust_sdjifooc_88c7bc97fa8400cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88c7bc97fa8400cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88c7bc97fa8400cc)]
    fn reference_88c7bc97fa8400cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88c7bc97fa8400cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98d21e21069d72eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98D21E21069D72EB,
        GROUP_NAME,
        "count_rust_well_known_98d21e21069d72eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98d21e21069d72eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98d21e21069d72eb)]
    fn rust_98d21e21069d72eb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98d21e21069d72eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98d21e21069d72eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98D21E21069D72EB,
        GROUP_NAME,
        "count_rust_well_known_98d21e21069d72eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98d21e21069d72eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98d21e21069d72eb)]
    fn reference_98d21e21069d72eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98d21e21069d72eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9b362efb8ab0727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9B362EFB8AB0727,
        GROUP_NAME,
        "count_rust_a_za_z_f9b362efb8ab0727"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9b362efb8ab0727)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9b362efb8ab0727)]
    fn rust_f9b362efb8ab0727(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9b362efb8ab0727"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9b362efb8ab0727(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9B362EFB8AB0727,
        GROUP_NAME,
        "count_rust_a_za_z_f9b362efb8ab0727"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9b362efb8ab0727)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9b362efb8ab0727)]
    fn reference_f9b362efb8ab0727(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9b362efb8ab0727"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdb4f33e17054aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDB4F33E17054AA1, GROUP_NAME, "count_rust_bdsw_fdb4f33e17054aa1")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdb4f33e17054aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdb4f33e17054aa1)]
    fn rust_fdb4f33e17054aa1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdb4f33e17054aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdb4f33e17054aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDB4F33E17054AA1,
        GROUP_NAME,
        "count_rust_bdsw_fdb4f33e17054aa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdb4f33e17054aa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdb4f33e17054aa1)]
    fn reference_fdb4f33e17054aa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdb4f33e17054aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_00625ef44ec17c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_00625EF44EC17C9E,
        GROUP_NAME,
        "count_rust_pattern_00625ef44ec17c9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_00625ef44ec17c9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_00625ef44ec17c9e)]
    fn rust_00625ef44ec17c9e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_00625ef44ec17c9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_00625ef44ec17c9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_00625EF44EC17C9E,
        GROUP_NAME,
        "count_rust_pattern_00625ef44ec17c9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_00625ef44ec17c9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_00625ef44ec17c9e)]
    fn reference_00625ef44ec17c9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_00625ef44ec17c9e"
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
                criterion::BenchmarkId::new(RUST_3964DD0F1954A6D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3964dd0f1954a6d6(regime);
                    bencher.iter(|| rust_3964dd0f1954a6d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3964DD0F1954A6D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3964dd0f1954a6d6(regime);
                    bencher.iter(|| reference_3964dd0f1954a6d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67C377B1F20ED691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67c377b1f20ed691(regime);
                    bencher.iter(|| rust_67c377b1f20ed691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67C377B1F20ED691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67c377b1f20ed691(regime);
                    bencher.iter(|| reference_67c377b1f20ed691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7187A273A807B4AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7187a273a807b4ac(regime);
                    bencher.iter(|| rust_7187a273a807b4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7187A273A807B4AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7187a273a807b4ac(regime);
                    bencher.iter(|| reference_7187a273a807b4ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9F08E9CA49B0E8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9f08e9ca49b0e8c(regime);
                    bencher.iter(|| rust_d9f08e9ca49b0e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9F08E9CA49B0E8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9f08e9ca49b0e8c(regime);
                    bencher.iter(|| reference_d9f08e9ca49b0e8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E24FDFA0D37E5B4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e24fdfa0d37e5b4c(regime);
                    bencher.iter(|| rust_e24fdfa0d37e5b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E24FDFA0D37E5B4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e24fdfa0d37e5b4c(regime);
                    bencher.iter(|| reference_e24fdfa0d37e5b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E629551693BC679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e629551693bc679(regime);
                    bencher.iter(|| rust_6e629551693bc679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E629551693BC679.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e629551693bc679(regime);
                    bencher.iter(|| reference_6e629551693bc679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A390AC0123F21A27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a390ac0123f21a27(regime);
                    bencher.iter(|| rust_a390ac0123f21a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A390AC0123F21A27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a390ac0123f21a27(regime);
                    bencher.iter(|| reference_a390ac0123f21a27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC8FCB3B7E38479D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc8fcb3b7e38479d(regime);
                    bencher.iter(|| rust_fc8fcb3b7e38479d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC8FCB3B7E38479D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc8fcb3b7e38479d(regime);
                    bencher.iter(|| reference_fc8fcb3b7e38479d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7E88EF47BC5C022.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7e88ef47bc5c022(regime);
                    bencher.iter(|| rust_d7e88ef47bc5c022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7E88EF47BC5C022.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7e88ef47bc5c022(regime);
                    bencher.iter(|| reference_d7e88ef47bc5c022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B65C97FE9DA463E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b65c97fe9da463e1(regime);
                    bencher.iter(|| rust_b65c97fe9da463e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B65C97FE9DA463E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b65c97fe9da463e1(regime);
                    bencher.iter(|| reference_b65c97fe9da463e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AE5E9D179267295.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ae5e9d179267295(regime);
                    bencher.iter(|| rust_3ae5e9d179267295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AE5E9D179267295.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ae5e9d179267295(regime);
                    bencher.iter(|| reference_3ae5e9d179267295(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_68CE143D56C9DF8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_68ce143d56c9df8a(regime);
                    bencher.iter(|| rust_68ce143d56c9df8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_68CE143D56C9DF8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_68ce143d56c9df8a(regime);
                    bencher.iter(|| reference_68ce143d56c9df8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69161E7813FCD836.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69161e7813fcd836(regime);
                    bencher.iter(|| rust_69161e7813fcd836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69161E7813FCD836.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69161e7813fcd836(regime);
                    bencher.iter(|| reference_69161e7813fcd836(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76A0311E6533E3E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76a0311e6533e3e0(regime);
                    bencher.iter(|| rust_76a0311e6533e3e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76A0311E6533E3E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76a0311e6533e3e0(regime);
                    bencher.iter(|| reference_76a0311e6533e3e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8E144733C3AD6E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8e144733c3ad6e6(regime);
                    bencher.iter(|| rust_b8e144733c3ad6e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8E144733C3AD6E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8e144733c3ad6e6(regime);
                    bencher.iter(|| reference_b8e144733c3ad6e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E84082CA64DED0A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e84082ca64ded0a7(regime);
                    bencher.iter(|| rust_e84082ca64ded0a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E84082CA64DED0A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e84082ca64ded0a7(regime);
                    bencher.iter(|| reference_e84082ca64ded0a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09E34F925A53E751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09e34f925a53e751(regime);
                    bencher.iter(|| rust_09e34f925a53e751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09E34F925A53E751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09e34f925a53e751(regime);
                    bencher.iter(|| reference_09e34f925a53e751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17919FD53083E823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17919fd53083e823(regime);
                    bencher.iter(|| rust_17919fd53083e823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17919FD53083E823.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17919fd53083e823(regime);
                    bencher.iter(|| reference_17919fd53083e823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EA47A726BB733F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ea47a726bb733f1(regime);
                    bencher.iter(|| rust_1ea47a726bb733f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EA47A726BB733F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ea47a726bb733f1(regime);
                    bencher.iter(|| reference_1ea47a726bb733f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72A801BA7C1C7415.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72a801ba7c1c7415(regime);
                    bencher.iter(|| rust_72a801ba7c1c7415(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72A801BA7C1C7415.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72a801ba7c1c7415(regime);
                    bencher.iter(|| reference_72a801ba7c1c7415(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_762D50471F4692B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_762d50471f4692b2(regime);
                    bencher.iter(|| rust_762d50471f4692b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_762D50471F4692B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_762d50471f4692b2(regime);
                    bencher.iter(|| reference_762d50471f4692b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79609E285C5ED785.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79609e285c5ed785(regime);
                    bencher.iter(|| rust_79609e285c5ed785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79609E285C5ED785.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79609e285c5ed785(regime);
                    bencher.iter(|| reference_79609e285c5ed785(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21580DF7E2393707.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21580df7e2393707(regime);
                    bencher.iter(|| rust_21580df7e2393707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21580DF7E2393707.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21580df7e2393707(regime);
                    bencher.iter(|| reference_21580df7e2393707(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3326ADC52B8384FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3326adc52b8384fe(regime);
                    bencher.iter(|| rust_3326adc52b8384fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3326ADC52B8384FE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3326adc52b8384fe(regime);
                    bencher.iter(|| reference_3326adc52b8384fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B8008E3E72B7530.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b8008e3e72b7530(regime);
                    bencher.iter(|| rust_4b8008e3e72b7530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B8008E3E72B7530.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b8008e3e72b7530(regime);
                    bencher.iter(|| reference_4b8008e3e72b7530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_631BF60CC7582881.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_631bf60cc7582881(regime);
                    bencher.iter(|| rust_631bf60cc7582881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_631BF60CC7582881.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_631bf60cc7582881(regime);
                    bencher.iter(|| reference_631bf60cc7582881(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DA7DE1154EA8813.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6da7de1154ea8813(regime);
                    bencher.iter(|| rust_6da7de1154ea8813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DA7DE1154EA8813.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6da7de1154ea8813(regime);
                    bencher.iter(|| reference_6da7de1154ea8813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88C7BC97FA8400CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88c7bc97fa8400cc(regime);
                    bencher.iter(|| rust_88c7bc97fa8400cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88C7BC97FA8400CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88c7bc97fa8400cc(regime);
                    bencher.iter(|| reference_88c7bc97fa8400cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98D21E21069D72EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98d21e21069d72eb(regime);
                    bencher.iter(|| rust_98d21e21069d72eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98D21E21069D72EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98d21e21069d72eb(regime);
                    bencher.iter(|| reference_98d21e21069d72eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9B362EFB8AB0727.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9b362efb8ab0727(regime);
                    bencher.iter(|| rust_f9b362efb8ab0727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9B362EFB8AB0727.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9b362efb8ab0727(regime);
                    bencher.iter(|| reference_f9b362efb8ab0727(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDB4F33E17054AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdb4f33e17054aa1(regime);
                    bencher.iter(|| rust_fdb4f33e17054aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDB4F33E17054AA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdb4f33e17054aa1(regime);
                    bencher.iter(|| reference_fdb4f33e17054aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_00625EF44EC17C9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_00625ef44ec17c9e(regime);
                    bencher.iter(|| rust_00625ef44ec17c9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_00625EF44EC17C9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_00625ef44ec17c9e(regime);
                    bencher.iter(|| reference_00625ef44ec17c9e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3964DD0F1954A6D6 , REFERENCE_3964DD0F1954A6D6 , RUST_67C377B1F20ED691 , REFERENCE_67C377B1F20ED691 , RUST_7187A273A807B4AC , REFERENCE_7187A273A807B4AC , RUST_D9F08E9CA49B0E8C , REFERENCE_D9F08E9CA49B0E8C , RUST_E24FDFA0D37E5B4C , REFERENCE_E24FDFA0D37E5B4C , RUST_6E629551693BC679 , REFERENCE_6E629551693BC679 , RUST_A390AC0123F21A27 , REFERENCE_A390AC0123F21A27 , RUST_FC8FCB3B7E38479D , REFERENCE_FC8FCB3B7E38479D , RUST_D7E88EF47BC5C022 , REFERENCE_D7E88EF47BC5C022 , RUST_B65C97FE9DA463E1 , REFERENCE_B65C97FE9DA463E1 , RUST_3AE5E9D179267295 , REFERENCE_3AE5E9D179267295 , RUST_68CE143D56C9DF8A , REFERENCE_68CE143D56C9DF8A , RUST_69161E7813FCD836 , REFERENCE_69161E7813FCD836 , RUST_76A0311E6533E3E0 , REFERENCE_76A0311E6533E3E0 , RUST_B8E144733C3AD6E6 , REFERENCE_B8E144733C3AD6E6 , RUST_E84082CA64DED0A7 , REFERENCE_E84082CA64DED0A7 , RUST_09E34F925A53E751 , REFERENCE_09E34F925A53E751 , RUST_17919FD53083E823 , REFERENCE_17919FD53083E823 , RUST_1EA47A726BB733F1 , REFERENCE_1EA47A726BB733F1 , RUST_72A801BA7C1C7415 , REFERENCE_72A801BA7C1C7415 , RUST_762D50471F4692B2 , REFERENCE_762D50471F4692B2 , RUST_79609E285C5ED785 , REFERENCE_79609E285C5ED785 , RUST_21580DF7E2393707 , REFERENCE_21580DF7E2393707 , RUST_3326ADC52B8384FE , REFERENCE_3326ADC52B8384FE , RUST_4B8008E3E72B7530 , REFERENCE_4B8008E3E72B7530 , RUST_631BF60CC7582881 , REFERENCE_631BF60CC7582881 , RUST_6DA7DE1154EA8813 , REFERENCE_6DA7DE1154EA8813 , RUST_88C7BC97FA8400CC , REFERENCE_88C7BC97FA8400CC , RUST_98D21E21069D72EB , REFERENCE_98D21E21069D72EB , RUST_F9B362EFB8AB0727 , REFERENCE_F9B362EFB8AB0727 , RUST_FDB4F33E17054AA1 , REFERENCE_FDB4F33E17054AA1 , RUST_00625EF44EC17C9E , REFERENCE_00625EF44EC17C9E] , } , } ,);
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
