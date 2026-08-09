//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_ascii_anchored_000";
regexity::regex!(Native0, "^(-[a-z]+-)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(-[a-z]+-)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(#+)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(#+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z][a-zA-Z0-9_]+$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z][a-zA-Z0-9_]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-zA-Z][a-zA-Z0-9\\-\\_]+$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z][a-zA-Z0-9\\-\\_]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-z_$][a-z_$@0-9]*", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-z_$][a-z_$@0-9]*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[_a-z$][_a-z$0-9]*$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[_a-z$][_a-z$0-9]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-z@][a-zA-Z0-9/%._-]*$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-z@][a-zA-Z0-9/%._-]*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-z-][a-z0-9-]*$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-z-][a-z0-9-]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-z][a-z0-9]*$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-z][a-z0-9]*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-z][a-z0-9+.-]*$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-z][a-z0-9+.-]*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[a-z][a-z-]*$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[a-z][a-z-]*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-z][a-zA-Z0-9]*$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-z][a-zA-Z0-9]*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-zA-Z_$][a-zA-Z_$0-9]*$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-zA-Z_$][a-zA-Z_$0-9]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-zA-Z_$][a-zA-Z0-9_$]*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-zA-Z_$][a-zA-Z0-9_$]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[1-9][0-9]*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[1-9][0-9]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-z][a-z0-9+.-]*:\\/\\/", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-z][a-z0-9+.-]*:\\/\\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z][A-Za-z0-9+.-]*:", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z][A-Za-z0-9+.-]*:", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-z][a-z0-9+.-]*:", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-z][a-z0-9+.-]*:", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-z][a-z0-9\\-+.]*:", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-z][a-z0-9\\-+.]*:", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[a-zA-Z][a-zA-Z0-9]*:[a-zA-Z][a-zA-Z0-9-]*[a-zA-Z0-9]$",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^[a-zA-Z][a-zA-Z0-9]*:[a-zA-Z][a-zA-Z0-9-]*[a-zA-Z0-9]$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[-+]0x[0-9a-f]+$", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[-+]0x[0-9a-f]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-z]:[/\\\\]?$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-z]:[/\\\\]?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(\\.\\.\\/)+src\\/", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(\\.\\.\\/)+src\\/", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[=<>\\/]+", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[=<>\\/]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[ \\t]+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[ \\t]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[0-7]+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[0-7]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[\\r\\n]+", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[\\r\\n]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[ \\t\\r\\n]+", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[ \\t\\r\\n]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[_.\\- ]+", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[_.\\- ]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[\\t\\n\\f\\r ]+", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[\\t\\n\\f\\r ]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[A-Z]+", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[A-Z]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[A-Z0-9]+$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[A-Z0-9]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8833usize,
        id: "939a9d16205b1153",
        pattern: "^(-[a-z]+-)",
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
        index: 8740usize,
        id: "f7d7496c0ad4fb80",
        pattern: "^(#+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 11576usize,
        id: "a95b093d6e556fd3",
        pattern: "^[a-zA-Z][a-zA-Z0-9_]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-constraints/sources/commands/constraints/query.ts",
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
        index: 11571usize,
        id: "bfd4fb1bbe09d8da",
        pattern: "^[a-zA-Z][a-zA-Z0-9\\-\\_]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/injected/src/selectorGenerator.ts",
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
        index: 11661usize,
        id: "685916cd0ae6e439",
        pattern: "^[a-z_$][a-z_$@0-9]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 11412usize,
        id: "2671d455e90a6ee7",
        pattern: "^[_a-z$][_a-z$0-9]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/property.js",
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
        index: 11480usize,
        id: "3aaf8b010ec89e57",
        pattern: "^[a-z@][a-zA-Z0-9/%._-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/compat/plugin-api.ts",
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
        index: 11434usize,
        id: "52cdfb1750b643b7",
        pattern: "^[a-z-][a-z0-9-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/canonicalize-candidates.ts",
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
        index: 11643usize,
        id: "57bf2dd723542a5d",
        pattern: "^[a-z][a-z0-9]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/text/naming-cases/src/index.ts",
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
        index: 11633usize,
        id: "71803b51f745d995",
        pattern: "^[a-z][a-z0-9+.-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/getOptionsFromRootManifest.ts",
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
        index: 11632usize,
        id: "a31d494f80e5ce4a",
        pattern: "^[a-z][a-z-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 11647usize,
        id: "c239085627a2043d",
        pattern: "^[a-z][a-zA-Z0-9]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/text/naming-cases/src/index.ts",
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
        index: 11591usize,
        id: "dd9b94a75041972d",
        pattern: "^[a-zA-Z_$][a-zA-Z_$0-9]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11590usize,
        id: "e0391956a91e41b7",
        pattern: "^[a-zA-Z_$][a-zA-Z0-9_$]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/codegen.ts",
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
        index: 11131usize,
        id: "f494114fd1a73138",
        pattern: "^[1-9][0-9]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/config/lib/umask.js",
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
        index: 11636usize,
        id: "06070036cd3ceb9b",
        pattern: "^[a-z][a-z0-9+.-]*:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/dashboard.tsx",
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
        index: 11203usize,
        id: "1e1ff1427774b65b",
        pattern: "^[A-Za-z][A-Za-z0-9+.-]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/EsmLoader.ts",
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
        index: 11634usize,
        id: "71802d51f745c1cb",
        pattern: "^[a-z][a-z0-9+.-]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/extractSourceMap.js",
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
        index: 11641usize,
        id: "a00d959c8feeb149",
        pattern: "^[a-z][a-z0-9\\-+.]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/core/utils/src/is-url.js",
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
        index: 11574usize,
        id: "8da102b48fb30e3a",
        pattern: "^[a-zA-Z][a-zA-Z0-9]*:[a-zA-Z][a-zA-Z0-9-]*[a-zA-Z0-9]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/element.js",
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
        index: 10985usize,
        id: "49057995c7964620",
        pattern: "^[-+]0x[0-9a-f]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 11628usize,
        id: "2d232fd62f2043f9",
        pattern: "^[a-z]:[/\\\\]?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/loadNpmrcFiles.ts",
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
        index: 9900usize,
        id: "9157bd11d7c5d019",
        pattern: "^(\\.\\.\\/)+src\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/html-reporter/playwright/gallery/main.tsx",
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
        index: 11138usize,
        id: "0602eb70d390621e",
        pattern: "^[=<>\\/]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 10926usize,
        id: "1dc1406bdaf143d2",
        pattern: "^[ \\t]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Manifest.ts",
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
        index: 11017usize,
        id: "375ebe758dba5bbe",
        pattern: "^[0-7]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/utils/char-source.js",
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
        index: 11265usize,
        id: "61e0028362b35e2a",
        pattern: "^[\\r\\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/versioning/src/changelog.ts",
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
        index: 10913usize,
        id: "9dca9731931ff61e",
        pattern: "^[ \\t\\r\\n]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/patterns.js",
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
        index: 11410usize,
        id: "b92def3bb922d328",
        pattern: "^[_.\\- ]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/conventions.js",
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
        index: 11281usize,
        id: "c95d82de66cc3218",
        pattern: "^[\\t\\n\\f\\r ]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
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
        index: 11154usize,
        id: "d28d426923b955d6",
        pattern: "^[A-Z]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 11148usize,
        id: "06158d50ca1ca5ec",
        pattern: "^[A-Z0-9]+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/config/reader/src/env.ts",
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
    fn setup_rust_939a9d16205b1153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_939A9D16205B1153, GROUP_NAME, "count_rust_a_z_939a9d16205b1153")]
    #[bench::empty(args = (0usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::space_run(args = (8usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::alternating(args = (10usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_939a9d16205b1153)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_939a9d16205b1153)]
    fn rust_939a9d16205b1153(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_939a9d16205b1153"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_939a9d16205b1153(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_939A9D16205B1153,
        GROUP_NAME,
        "count_rust_a_z_939a9d16205b1153"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_939a9d16205b1153)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_939a9d16205b1153)]
    fn reference_939a9d16205b1153(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_939a9d16205b1153"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7d7496c0ad4fb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7D7496C0AD4FB80,
        GROUP_NAME,
        "count_rust_pattern_f7d7496c0ad4fb80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7d7496c0ad4fb80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7d7496c0ad4fb80)]
    fn rust_f7d7496c0ad4fb80(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7d7496c0ad4fb80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7d7496c0ad4fb80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7D7496C0AD4FB80,
        GROUP_NAME,
        "count_rust_pattern_f7d7496c0ad4fb80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7d7496c0ad4fb80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7d7496c0ad4fb80)]
    fn reference_f7d7496c0ad4fb80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7d7496c0ad4fb80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a95b093d6e556fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A95B093D6E556FD3,
        GROUP_NAME,
        "count_rust_a_za_z_a_a95b093d6e556fd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a95b093d6e556fd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a95b093d6e556fd3)]
    fn rust_a95b093d6e556fd3(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a95b093d6e556fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a95b093d6e556fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A95B093D6E556FD3,
        GROUP_NAME,
        "count_rust_a_za_z_a_a95b093d6e556fd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a95b093d6e556fd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a95b093d6e556fd3)]
    fn reference_a95b093d6e556fd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a95b093d6e556fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfd4fb1bbe09d8da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BFD4FB1BBE09D8DA,
        GROUP_NAME,
        "count_rust_a_za_z_a_bfd4fb1bbe09d8da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfd4fb1bbe09d8da)]
    fn rust_bfd4fb1bbe09d8da(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfd4fb1bbe09d8da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfd4fb1bbe09d8da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFD4FB1BBE09D8DA,
        GROUP_NAME,
        "count_rust_a_za_z_a_bfd4fb1bbe09d8da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfd4fb1bbe09d8da)]
    fn reference_bfd4fb1bbe09d8da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfd4fb1bbe09d8da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_685916cd0ae6e439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_685916CD0AE6E439,
        GROUP_NAME,
        "count_rust_a_z_a_z_685916cd0ae6e439"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::space_run(args = (8usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::alternating(args = (10usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_685916cd0ae6e439)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_685916cd0ae6e439)]
    fn rust_685916cd0ae6e439(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_685916cd0ae6e439"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_685916cd0ae6e439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_685916CD0AE6E439,
        GROUP_NAME,
        "count_rust_a_z_a_z_685916cd0ae6e439"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_685916cd0ae6e439)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_685916cd0ae6e439)]
    fn reference_685916cd0ae6e439(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_685916cd0ae6e439"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2671d455e90a6ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2671D455E90A6EE7,
        GROUP_NAME,
        "count_rust_a_z_a_z_2671d455e90a6ee7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2671d455e90a6ee7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2671d455e90a6ee7)]
    fn rust_2671d455e90a6ee7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2671d455e90a6ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2671d455e90a6ee7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2671D455E90A6EE7,
        GROUP_NAME,
        "count_rust_a_z_a_z_2671d455e90a6ee7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2671d455e90a6ee7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2671d455e90a6ee7)]
    fn reference_2671d455e90a6ee7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2671d455e90a6ee7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3aaf8b010ec89e57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AAF8B010EC89E57,
        GROUP_NAME,
        "count_rust_a_z_a_za_3aaf8b010ec89e57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3aaf8b010ec89e57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3aaf8b010ec89e57)]
    fn rust_3aaf8b010ec89e57(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3aaf8b010ec89e57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3aaf8b010ec89e57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AAF8B010EC89E57,
        GROUP_NAME,
        "count_rust_a_z_a_za_3aaf8b010ec89e57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3aaf8b010ec89e57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3aaf8b010ec89e57)]
    fn reference_3aaf8b010ec89e57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3aaf8b010ec89e57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52cdfb1750b643b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CDFB1750B643B7,
        GROUP_NAME,
        "count_rust_a_z_a_z0_52cdfb1750b643b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52cdfb1750b643b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52cdfb1750b643b7)]
    fn rust_52cdfb1750b643b7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52cdfb1750b643b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52cdfb1750b643b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CDFB1750B643B7,
        GROUP_NAME,
        "count_rust_a_z_a_z0_52cdfb1750b643b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52cdfb1750b643b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52cdfb1750b643b7)]
    fn reference_52cdfb1750b643b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52cdfb1750b643b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57bf2dd723542a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57BF2DD723542A5D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_57bf2dd723542a5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57bf2dd723542a5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57bf2dd723542a5d)]
    fn rust_57bf2dd723542a5d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57bf2dd723542a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57bf2dd723542a5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57BF2DD723542A5D,
        GROUP_NAME,
        "count_rust_a_z_a_z0_57bf2dd723542a5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57bf2dd723542a5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57bf2dd723542a5d)]
    fn reference_57bf2dd723542a5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57bf2dd723542a5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71803b51f745d995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71803B51F745D995,
        GROUP_NAME,
        "count_rust_a_z_a_z0_71803b51f745d995"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71803b51f745d995)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71803b51f745d995)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71803b51f745d995)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71803b51f745d995)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71803b51f745d995)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71803b51f745d995)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71803b51f745d995)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71803b51f745d995)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71803b51f745d995)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71803b51f745d995)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71803b51f745d995)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71803b51f745d995)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71803b51f745d995)]
    fn rust_71803b51f745d995(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71803b51f745d995"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71803b51f745d995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71803B51F745D995,
        GROUP_NAME,
        "count_rust_a_z_a_z0_71803b51f745d995"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71803b51f745d995)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71803b51f745d995)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71803b51f745d995)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71803b51f745d995)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71803b51f745d995)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71803b51f745d995)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71803b51f745d995)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71803b51f745d995)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71803b51f745d995)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71803b51f745d995)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71803b51f745d995)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71803b51f745d995)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71803b51f745d995)]
    fn reference_71803b51f745d995(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71803b51f745d995"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a31d494f80e5ce4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A31D494F80E5CE4A,
        GROUP_NAME,
        "count_rust_a_z_a_z_a31d494f80e5ce4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a31d494f80e5ce4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a31d494f80e5ce4a)]
    fn rust_a31d494f80e5ce4a(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a31d494f80e5ce4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a31d494f80e5ce4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A31D494F80E5CE4A,
        GROUP_NAME,
        "count_rust_a_z_a_z_a31d494f80e5ce4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a31d494f80e5ce4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a31d494f80e5ce4a)]
    fn reference_a31d494f80e5ce4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a31d494f80e5ce4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c239085627a2043d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C239085627A2043D,
        GROUP_NAME,
        "count_rust_a_z_a_za_c239085627a2043d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c239085627a2043d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c239085627a2043d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c239085627a2043d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c239085627a2043d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c239085627a2043d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c239085627a2043d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c239085627a2043d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c239085627a2043d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c239085627a2043d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c239085627a2043d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c239085627a2043d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c239085627a2043d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c239085627a2043d)]
    fn rust_c239085627a2043d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c239085627a2043d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c239085627a2043d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C239085627A2043D,
        GROUP_NAME,
        "count_rust_a_z_a_za_c239085627a2043d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c239085627a2043d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c239085627a2043d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c239085627a2043d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c239085627a2043d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c239085627a2043d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c239085627a2043d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c239085627a2043d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c239085627a2043d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c239085627a2043d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c239085627a2043d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c239085627a2043d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c239085627a2043d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c239085627a2043d)]
    fn reference_c239085627a2043d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c239085627a2043d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9b94a75041972d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9B94A75041972D,
        GROUP_NAME,
        "count_rust_a_za_z_a_dd9b94a75041972d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9b94a75041972d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9b94a75041972d)]
    fn rust_dd9b94a75041972d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9b94a75041972d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9b94a75041972d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9B94A75041972D,
        GROUP_NAME,
        "count_rust_a_za_z_a_dd9b94a75041972d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9b94a75041972d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9b94a75041972d)]
    fn reference_dd9b94a75041972d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9b94a75041972d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0391956a91e41b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0391956A91E41B7,
        GROUP_NAME,
        "count_rust_a_za_z_a_e0391956a91e41b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0391956a91e41b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0391956a91e41b7)]
    fn rust_e0391956a91e41b7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0391956a91e41b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0391956a91e41b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0391956A91E41B7,
        GROUP_NAME,
        "count_rust_a_za_z_a_e0391956a91e41b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0391956a91e41b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0391956a91e41b7)]
    fn reference_e0391956a91e41b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0391956a91e41b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f494114fd1a73138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F494114FD1A73138,
        GROUP_NAME,
        "count_rust_1_9_0_9_f494114fd1a73138"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f494114fd1a73138)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f494114fd1a73138)]
    fn rust_f494114fd1a73138(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f494114fd1a73138"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f494114fd1a73138(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F494114FD1A73138,
        GROUP_NAME,
        "count_rust_1_9_0_9_f494114fd1a73138"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f494114fd1a73138)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f494114fd1a73138)]
    fn reference_f494114fd1a73138(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f494114fd1a73138"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06070036cd3ceb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06070036CD3CEB9B,
        GROUP_NAME,
        "count_rust_a_z_a_z0_06070036cd3ceb9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06070036cd3ceb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06070036cd3ceb9b)]
    fn rust_06070036cd3ceb9b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06070036cd3ceb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06070036cd3ceb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06070036CD3CEB9B,
        GROUP_NAME,
        "count_rust_a_z_a_z0_06070036cd3ceb9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06070036cd3ceb9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06070036cd3ceb9b)]
    fn reference_06070036cd3ceb9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06070036cd3ceb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e1ff1427774b65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E1FF1427774B65B,
        GROUP_NAME,
        "count_rust_a_za_z_a_1e1ff1427774b65b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e1ff1427774b65b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e1ff1427774b65b)]
    fn rust_1e1ff1427774b65b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e1ff1427774b65b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e1ff1427774b65b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E1FF1427774B65B,
        GROUP_NAME,
        "count_rust_a_za_z_a_1e1ff1427774b65b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e1ff1427774b65b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e1ff1427774b65b)]
    fn reference_1e1ff1427774b65b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e1ff1427774b65b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71802d51f745c1cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71802D51F745C1CB,
        GROUP_NAME,
        "count_rust_a_z_a_z0_71802d51f745c1cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71802d51f745c1cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71802d51f745c1cb)]
    fn rust_71802d51f745c1cb(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71802d51f745c1cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71802d51f745c1cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71802D51F745C1CB,
        GROUP_NAME,
        "count_rust_a_z_a_z0_71802d51f745c1cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71802d51f745c1cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71802d51f745c1cb)]
    fn reference_71802d51f745c1cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71802d51f745c1cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a00d959c8feeb149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A00D959C8FEEB149,
        GROUP_NAME,
        "count_rust_a_z_a_z0_a00d959c8feeb149"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a00d959c8feeb149)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a00d959c8feeb149)]
    fn rust_a00d959c8feeb149(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a00d959c8feeb149"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a00d959c8feeb149(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A00D959C8FEEB149,
        GROUP_NAME,
        "count_rust_a_z_a_z0_a00d959c8feeb149"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a00d959c8feeb149)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a00d959c8feeb149)]
    fn reference_a00d959c8feeb149(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a00d959c8feeb149"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8da102b48fb30e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DA102B48FB30E3A,
        GROUP_NAME,
        "count_rust_a_za_z_a_8da102b48fb30e3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8da102b48fb30e3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8da102b48fb30e3a)]
    fn rust_8da102b48fb30e3a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8da102b48fb30e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8da102b48fb30e3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DA102B48FB30E3A,
        GROUP_NAME,
        "count_rust_a_za_z_a_8da102b48fb30e3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8da102b48fb30e3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8da102b48fb30e3a)]
    fn reference_8da102b48fb30e3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8da102b48fb30e3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_49057995c7964620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_49057995C7964620,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_49057995c7964620"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_49057995c7964620)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_49057995c7964620)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_49057995c7964620)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_49057995c7964620)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_49057995c7964620)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_49057995c7964620)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_49057995c7964620)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_49057995c7964620)]
    #[bench::space_run(args = (8usize), setup = setup_rust_49057995c7964620)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_49057995c7964620)]
    #[bench::alternating(args = (10usize), setup = setup_rust_49057995c7964620)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_49057995c7964620)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_49057995c7964620)]
    fn rust_49057995c7964620(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_49057995c7964620"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49057995c7964620(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49057995C7964620,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_49057995c7964620"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49057995c7964620)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49057995c7964620)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49057995c7964620)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49057995c7964620)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49057995c7964620)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49057995c7964620)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49057995c7964620)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49057995c7964620)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49057995c7964620)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49057995c7964620)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49057995c7964620)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49057995c7964620)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49057995c7964620)]
    fn reference_49057995c7964620(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49057995c7964620"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d232fd62f2043f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D232FD62F2043F9, GROUP_NAME, "count_rust_a_z_2d232fd62f2043f9")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d232fd62f2043f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d232fd62f2043f9)]
    fn rust_2d232fd62f2043f9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d232fd62f2043f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d232fd62f2043f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D232FD62F2043F9,
        GROUP_NAME,
        "count_rust_a_z_2d232fd62f2043f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d232fd62f2043f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d232fd62f2043f9)]
    fn reference_2d232fd62f2043f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d232fd62f2043f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9157bd11d7c5d019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9157BD11D7C5D019, GROUP_NAME, "count_rust_src_9157bd11d7c5d019")]
    #[bench::empty(args = (0usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9157bd11d7c5d019)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9157bd11d7c5d019)]
    fn rust_9157bd11d7c5d019(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9157bd11d7c5d019"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9157bd11d7c5d019(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9157BD11D7C5D019,
        GROUP_NAME,
        "count_rust_src_9157bd11d7c5d019"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9157bd11d7c5d019)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9157bd11d7c5d019)]
    fn reference_9157bd11d7c5d019(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9157bd11d7c5d019"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0602eb70d390621e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0602EB70D390621E,
        GROUP_NAME,
        "count_rust_pattern_0602eb70d390621e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0602eb70d390621e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0602eb70d390621e)]
    fn rust_0602eb70d390621e(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0602eb70d390621e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0602eb70d390621e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0602EB70D390621E,
        GROUP_NAME,
        "count_rust_pattern_0602eb70d390621e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0602eb70d390621e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0602eb70d390621e)]
    fn reference_0602eb70d390621e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0602eb70d390621e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dc1406bdaf143d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DC1406BDAF143D2, GROUP_NAME, "count_rust_t_1dc1406bdaf143d2")]
    #[bench::empty(args = (0usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dc1406bdaf143d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dc1406bdaf143d2)]
    fn rust_1dc1406bdaf143d2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dc1406bdaf143d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dc1406bdaf143d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DC1406BDAF143D2,
        GROUP_NAME,
        "count_rust_t_1dc1406bdaf143d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dc1406bdaf143d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dc1406bdaf143d2)]
    fn reference_1dc1406bdaf143d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dc1406bdaf143d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_375ebe758dba5bbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_375EBE758DBA5BBE, GROUP_NAME, "count_rust_0_7_375ebe758dba5bbe")]
    #[bench::empty(args = (0usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_375ebe758dba5bbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_375ebe758dba5bbe)]
    fn rust_375ebe758dba5bbe(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_375ebe758dba5bbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_375ebe758dba5bbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_375EBE758DBA5BBE,
        GROUP_NAME,
        "count_rust_0_7_375ebe758dba5bbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_375ebe758dba5bbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_375ebe758dba5bbe)]
    fn reference_375ebe758dba5bbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_375ebe758dba5bbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61e0028362b35e2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61E0028362B35E2A, GROUP_NAME, "count_rust_r_n_61e0028362b35e2a")]
    #[bench::empty(args = (0usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61e0028362b35e2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61e0028362b35e2a)]
    fn rust_61e0028362b35e2a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61e0028362b35e2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61e0028362b35e2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61E0028362B35E2A,
        GROUP_NAME,
        "count_rust_r_n_61e0028362b35e2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61e0028362b35e2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61e0028362b35e2a)]
    fn reference_61e0028362b35e2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61e0028362b35e2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dca9731931ff61e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9DCA9731931FF61E, GROUP_NAME, "count_rust_t_r_n_9dca9731931ff61e")]
    #[bench::empty(args = (0usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dca9731931ff61e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dca9731931ff61e)]
    fn rust_9dca9731931ff61e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dca9731931ff61e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dca9731931ff61e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DCA9731931FF61E,
        GROUP_NAME,
        "count_rust_t_r_n_9dca9731931ff61e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dca9731931ff61e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dca9731931ff61e)]
    fn reference_9dca9731931ff61e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dca9731931ff61e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b92def3bb922d328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B92DEF3BB922D328,
        GROUP_NAME,
        "count_rust_pattern_b92def3bb922d328"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b92def3bb922d328)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b92def3bb922d328)]
    fn rust_b92def3bb922d328(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b92def3bb922d328"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b92def3bb922d328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B92DEF3BB922D328,
        GROUP_NAME,
        "count_rust_pattern_b92def3bb922d328"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b92def3bb922d328)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b92def3bb922d328)]
    fn reference_b92def3bb922d328(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b92def3bb922d328"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c95d82de66cc3218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C95D82DE66CC3218,
        GROUP_NAME,
        "count_rust_t_n_f_r_c95d82de66cc3218"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c95d82de66cc3218)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c95d82de66cc3218)]
    fn rust_c95d82de66cc3218(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c95d82de66cc3218"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c95d82de66cc3218(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C95D82DE66CC3218,
        GROUP_NAME,
        "count_rust_t_n_f_r_c95d82de66cc3218"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c95d82de66cc3218)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c95d82de66cc3218)]
    fn reference_c95d82de66cc3218(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c95d82de66cc3218"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d28d426923b955d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D28D426923B955D6, GROUP_NAME, "count_rust_a_z_d28d426923b955d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d28d426923b955d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d28d426923b955d6)]
    fn rust_d28d426923b955d6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d28d426923b955d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d28d426923b955d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D28D426923B955D6,
        GROUP_NAME,
        "count_rust_a_z_d28d426923b955d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d28d426923b955d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d28d426923b955d6)]
    fn reference_d28d426923b955d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d28d426923b955d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06158d50ca1ca5ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_06158D50CA1CA5EC,
        GROUP_NAME,
        "count_rust_a_z0_9_06158d50ca1ca5ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06158d50ca1ca5ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06158d50ca1ca5ec)]
    fn rust_06158d50ca1ca5ec(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06158d50ca1ca5ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06158d50ca1ca5ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06158D50CA1CA5EC,
        GROUP_NAME,
        "count_rust_a_z0_9_06158d50ca1ca5ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06158d50ca1ca5ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06158d50ca1ca5ec)]
    fn reference_06158d50ca1ca5ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06158d50ca1ca5ec"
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
                criterion::BenchmarkId::new(RUST_939A9D16205B1153.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_939a9d16205b1153(regime);
                    bencher.iter(|| rust_939a9d16205b1153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_939A9D16205B1153.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_939a9d16205b1153(regime);
                    bencher.iter(|| reference_939a9d16205b1153(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7D7496C0AD4FB80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7d7496c0ad4fb80(regime);
                    bencher.iter(|| rust_f7d7496c0ad4fb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7D7496C0AD4FB80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7d7496c0ad4fb80(regime);
                    bencher.iter(|| reference_f7d7496c0ad4fb80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A95B093D6E556FD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a95b093d6e556fd3(regime);
                    bencher.iter(|| rust_a95b093d6e556fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A95B093D6E556FD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a95b093d6e556fd3(regime);
                    bencher.iter(|| reference_a95b093d6e556fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFD4FB1BBE09D8DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfd4fb1bbe09d8da(regime);
                    bencher.iter(|| rust_bfd4fb1bbe09d8da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFD4FB1BBE09D8DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfd4fb1bbe09d8da(regime);
                    bencher.iter(|| reference_bfd4fb1bbe09d8da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_685916CD0AE6E439.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_685916cd0ae6e439(regime);
                    bencher.iter(|| rust_685916cd0ae6e439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_685916CD0AE6E439.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_685916cd0ae6e439(regime);
                    bencher.iter(|| reference_685916cd0ae6e439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2671D455E90A6EE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2671d455e90a6ee7(regime);
                    bencher.iter(|| rust_2671d455e90a6ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2671D455E90A6EE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2671d455e90a6ee7(regime);
                    bencher.iter(|| reference_2671d455e90a6ee7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AAF8B010EC89E57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3aaf8b010ec89e57(regime);
                    bencher.iter(|| rust_3aaf8b010ec89e57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AAF8B010EC89E57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3aaf8b010ec89e57(regime);
                    bencher.iter(|| reference_3aaf8b010ec89e57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CDFB1750B643B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52cdfb1750b643b7(regime);
                    bencher.iter(|| rust_52cdfb1750b643b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CDFB1750B643B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52cdfb1750b643b7(regime);
                    bencher.iter(|| reference_52cdfb1750b643b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57BF2DD723542A5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57bf2dd723542a5d(regime);
                    bencher.iter(|| rust_57bf2dd723542a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57BF2DD723542A5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57bf2dd723542a5d(regime);
                    bencher.iter(|| reference_57bf2dd723542a5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71803B51F745D995.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71803b51f745d995(regime);
                    bencher.iter(|| rust_71803b51f745d995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71803B51F745D995.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71803b51f745d995(regime);
                    bencher.iter(|| reference_71803b51f745d995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A31D494F80E5CE4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a31d494f80e5ce4a(regime);
                    bencher.iter(|| rust_a31d494f80e5ce4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A31D494F80E5CE4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a31d494f80e5ce4a(regime);
                    bencher.iter(|| reference_a31d494f80e5ce4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C239085627A2043D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c239085627a2043d(regime);
                    bencher.iter(|| rust_c239085627a2043d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C239085627A2043D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c239085627a2043d(regime);
                    bencher.iter(|| reference_c239085627a2043d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9B94A75041972D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9b94a75041972d(regime);
                    bencher.iter(|| rust_dd9b94a75041972d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9B94A75041972D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9b94a75041972d(regime);
                    bencher.iter(|| reference_dd9b94a75041972d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0391956A91E41B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0391956a91e41b7(regime);
                    bencher.iter(|| rust_e0391956a91e41b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0391956A91E41B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0391956a91e41b7(regime);
                    bencher.iter(|| reference_e0391956a91e41b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F494114FD1A73138.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f494114fd1a73138(regime);
                    bencher.iter(|| rust_f494114fd1a73138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F494114FD1A73138.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f494114fd1a73138(regime);
                    bencher.iter(|| reference_f494114fd1a73138(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06070036CD3CEB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06070036cd3ceb9b(regime);
                    bencher.iter(|| rust_06070036cd3ceb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06070036CD3CEB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06070036cd3ceb9b(regime);
                    bencher.iter(|| reference_06070036cd3ceb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E1FF1427774B65B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e1ff1427774b65b(regime);
                    bencher.iter(|| rust_1e1ff1427774b65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E1FF1427774B65B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e1ff1427774b65b(regime);
                    bencher.iter(|| reference_1e1ff1427774b65b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71802D51F745C1CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71802d51f745c1cb(regime);
                    bencher.iter(|| rust_71802d51f745c1cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71802D51F745C1CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71802d51f745c1cb(regime);
                    bencher.iter(|| reference_71802d51f745c1cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A00D959C8FEEB149.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a00d959c8feeb149(regime);
                    bencher.iter(|| rust_a00d959c8feeb149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A00D959C8FEEB149.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a00d959c8feeb149(regime);
                    bencher.iter(|| reference_a00d959c8feeb149(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DA102B48FB30E3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8da102b48fb30e3a(regime);
                    bencher.iter(|| rust_8da102b48fb30e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DA102B48FB30E3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8da102b48fb30e3a(regime);
                    bencher.iter(|| reference_8da102b48fb30e3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_49057995C7964620.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_49057995c7964620(regime);
                    bencher.iter(|| rust_49057995c7964620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49057995C7964620.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49057995c7964620(regime);
                    bencher.iter(|| reference_49057995c7964620(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D232FD62F2043F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d232fd62f2043f9(regime);
                    bencher.iter(|| rust_2d232fd62f2043f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D232FD62F2043F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d232fd62f2043f9(regime);
                    bencher.iter(|| reference_2d232fd62f2043f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9157BD11D7C5D019.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9157bd11d7c5d019(regime);
                    bencher.iter(|| rust_9157bd11d7c5d019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9157BD11D7C5D019.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9157bd11d7c5d019(regime);
                    bencher.iter(|| reference_9157bd11d7c5d019(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0602EB70D390621E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0602eb70d390621e(regime);
                    bencher.iter(|| rust_0602eb70d390621e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0602EB70D390621E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0602eb70d390621e(regime);
                    bencher.iter(|| reference_0602eb70d390621e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DC1406BDAF143D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dc1406bdaf143d2(regime);
                    bencher.iter(|| rust_1dc1406bdaf143d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DC1406BDAF143D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dc1406bdaf143d2(regime);
                    bencher.iter(|| reference_1dc1406bdaf143d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_375EBE758DBA5BBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_375ebe758dba5bbe(regime);
                    bencher.iter(|| rust_375ebe758dba5bbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_375EBE758DBA5BBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_375ebe758dba5bbe(regime);
                    bencher.iter(|| reference_375ebe758dba5bbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61E0028362B35E2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61e0028362b35e2a(regime);
                    bencher.iter(|| rust_61e0028362b35e2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61E0028362B35E2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61e0028362b35e2a(regime);
                    bencher.iter(|| reference_61e0028362b35e2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DCA9731931FF61E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dca9731931ff61e(regime);
                    bencher.iter(|| rust_9dca9731931ff61e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DCA9731931FF61E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dca9731931ff61e(regime);
                    bencher.iter(|| reference_9dca9731931ff61e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B92DEF3BB922D328.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b92def3bb922d328(regime);
                    bencher.iter(|| rust_b92def3bb922d328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B92DEF3BB922D328.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b92def3bb922d328(regime);
                    bencher.iter(|| reference_b92def3bb922d328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C95D82DE66CC3218.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c95d82de66cc3218(regime);
                    bencher.iter(|| rust_c95d82de66cc3218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C95D82DE66CC3218.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c95d82de66cc3218(regime);
                    bencher.iter(|| reference_c95d82de66cc3218(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D28D426923B955D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d28d426923b955d6(regime);
                    bencher.iter(|| rust_d28d426923b955d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D28D426923B955D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d28d426923b955d6(regime);
                    bencher.iter(|| reference_d28d426923b955d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06158D50CA1CA5EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06158d50ca1ca5ec(regime);
                    bencher.iter(|| rust_06158d50ca1ca5ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06158D50CA1CA5EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06158d50ca1ca5ec(regime);
                    bencher.iter(|| reference_06158d50ca1ca5ec(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_939A9D16205B1153 , REFERENCE_939A9D16205B1153 , RUST_F7D7496C0AD4FB80 , REFERENCE_F7D7496C0AD4FB80 , RUST_A95B093D6E556FD3 , REFERENCE_A95B093D6E556FD3 , RUST_BFD4FB1BBE09D8DA , REFERENCE_BFD4FB1BBE09D8DA , RUST_685916CD0AE6E439 , REFERENCE_685916CD0AE6E439 , RUST_2671D455E90A6EE7 , REFERENCE_2671D455E90A6EE7 , RUST_3AAF8B010EC89E57 , REFERENCE_3AAF8B010EC89E57 , RUST_52CDFB1750B643B7 , REFERENCE_52CDFB1750B643B7 , RUST_57BF2DD723542A5D , REFERENCE_57BF2DD723542A5D , RUST_71803B51F745D995 , REFERENCE_71803B51F745D995 , RUST_A31D494F80E5CE4A , REFERENCE_A31D494F80E5CE4A , RUST_C239085627A2043D , REFERENCE_C239085627A2043D , RUST_DD9B94A75041972D , REFERENCE_DD9B94A75041972D , RUST_E0391956A91E41B7 , REFERENCE_E0391956A91E41B7 , RUST_F494114FD1A73138 , REFERENCE_F494114FD1A73138 , RUST_06070036CD3CEB9B , REFERENCE_06070036CD3CEB9B , RUST_1E1FF1427774B65B , REFERENCE_1E1FF1427774B65B , RUST_71802D51F745C1CB , REFERENCE_71802D51F745C1CB , RUST_A00D959C8FEEB149 , REFERENCE_A00D959C8FEEB149 , RUST_8DA102B48FB30E3A , REFERENCE_8DA102B48FB30E3A , RUST_49057995C7964620 , REFERENCE_49057995C7964620 , RUST_2D232FD62F2043F9 , REFERENCE_2D232FD62F2043F9 , RUST_9157BD11D7C5D019 , REFERENCE_9157BD11D7C5D019 , RUST_0602EB70D390621E , REFERENCE_0602EB70D390621E , RUST_1DC1406BDAF143D2 , REFERENCE_1DC1406BDAF143D2 , RUST_375EBE758DBA5BBE , REFERENCE_375EBE758DBA5BBE , RUST_61E0028362B35E2A , REFERENCE_61E0028362B35E2A , RUST_9DCA9731931FF61E , REFERENCE_9DCA9731931FF61E , RUST_B92DEF3BB922D328 , REFERENCE_B92DEF3BB922D328 , RUST_C95D82DE66CC3218 , REFERENCE_C95D82DE66CC3218 , RUST_D28D426923B955D6 , REFERENCE_D28D426923B955D6 , RUST_06158D50CA1CA5EC , REFERENCE_06158D50CA1CA5EC] , } , } ,);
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
