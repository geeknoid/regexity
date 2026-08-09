//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^(.*)\\[\\]\\.?(.*)$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(.*)\\[\\]\\.?(.*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?<leadingSpace> *)[^\\n\\r ]",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(?<leadingSpace> *)[^\\n\\r ]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(!?)(<rootDir>\\/)(.*)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(!?)(<rootDir>\\/)(.*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(×|x)\\s+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(×|x)\\s+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(\\*\\*Prettier ).*?(\\*\\*)$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\*\\*Prettier ).*?(\\*\\*)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(- Prettier Version: ).*$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(- Prettier Version: ).*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(node)@(.+)$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(node)@(.+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(returns): (.*)", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(returns): (.*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(type): (.*)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(type): (.*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(argument): (.*)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(argument): (.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^[\\/\\\\][\\/\\\\](\\.[\\/\\\\])?(.*)$",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^[\\/\\\\][\\/\\\\](\\.[\\/\\\\])?(.*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[a-zA-Z][\\w+\\-.]+:", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[a-zA-Z][\\w+\\-.]+:", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[A-Z][\\w.-]*$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[A-Z][\\w.-]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[1-9]\\d*$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[1-9]\\d*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[A-Za-z]\\w*$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[A-Za-z]\\w*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[_$a-zA-Z][\\w$]*$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[_$a-zA-Z][\\w$]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z_$][\\w$]*$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z_$][\\w$]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[a-zA-Z_$][\\w$]*$", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[a-zA-Z_$][\\w$]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[$_a-z][\\w$]*(?:-[$_a-z][\\w$])*$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[$_a-z][\\w$]*(?:-[$_a-z][\\w$])*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^[a-z][a-z\\d+\\-.]*:\\/\\/",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-z][a-z\\d+\\-.]*:\\/\\/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^[a-zA-Z][a-zA-Z\\d+\\-.]*:",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z][a-zA-Z\\d+\\-.]*:", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-z][a-z\\d+\\-.]*:", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-z][a-z\\d+\\-.]*:", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[A-Z_][.\\w-]*\\(", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[A-Z_][.\\w-]*\\(", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^[\"']tailwindcss\\/.*?[\"']$",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[\"']tailwindcss\\/.*?[\"']$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([.-]|[^a-z0-9_-])+", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([.-]|[^a-z0-9_-])+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^[\\s]+", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^[\\s]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^[^a-zA-Z$_]+", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^[^a-zA-Z$_]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[^-]+", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[^-]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\D+", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\D+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s+", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[\\s\\S]+", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[\\s\\S]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[^<?]+", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[^<?]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8867usize,
        id: "d814fbdf5fc874b0",
        pattern: "^(.*)\\[\\]\\.?(.*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/queryable.js",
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
        index: 9353usize,
        id: "4fd807b92f3ff6c5",
        pattern: "^(?<leadingSpace> *)[^\\n\\r ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/utilities.js",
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
        index: 8733usize,
        id: "dde95e114ac0dc94",
        pattern: "^(!?)(<rootDir>\\/)(.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-config/src/normalize.ts",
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
        index: 10288usize,
        id: "4a2c4025404d0182",
        pattern: "^(×|x)\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/optimizers/swc/src/SwcOptimizer.js",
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
        index: 9885usize,
        id: "4d1ac4477e25ed79",
        pattern: "^(\\*\\*Prettier ).*?(\\*\\*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-version.js",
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
        index: 8820usize,
        id: "8cc0221a7317a49e",
        pattern: "^(- Prettier Version: ).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/release/steps/update-version.js",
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
        index: 10232usize,
        id: "655597b377671c34",
        pattern: "^(node)@(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/commands/src/pack-app/packApp.ts",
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
        index: 10248usize,
        id: "79a4d677d2ccd530",
        pattern: "^(returns): (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 10274usize,
        id: "e02b45d03c61e39f",
        pattern: "^(type): (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 10104usize,
        id: "e15754355c2fa222",
        pattern: "^(argument): (.*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 11239usize,
        id: "267095aba6095203",
        pattern: "^[\\/\\\\][\\/\\\\](\\.[\\/\\\\])?(.*)$",
        engine: "Rust regress",
        url: "https://github.com/yarnpkg/pnp-rs/blob/7296f196369a2799fe12124f1c2080e335908b0c/src/util.rs#L42",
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
        index: 11561usize,
        id: "636ee9620cbfd027",
        pattern: "^[a-zA-Z][\\w+\\-.]+:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-source-map/src/nodeFileReader.ts",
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
        index: 11160usize,
        id: "5a1bc4d553f3eccf",
        pattern: "^[A-Z][\\w.-]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/path/src/index.ts",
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
        index: 11133usize,
        id: "697924eeb345a90c",
        pattern: "^[1-9]\\d*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/scripts/checkChangelog.mjs",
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
        index: 11209usize,
        id: "8d124a2eecdd3706",
        pattern: "^[A-Za-z]\\w*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-html-data.js",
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
        index: 11409usize,
        id: "b1bf4bb601a96a09",
        pattern: "^[_$a-zA-Z][\\w$]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/env/env-loader.ts",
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
        index: 11212usize,
        id: "b759a8b3a893a045",
        pattern: "^[A-Za-z_$][\\w$]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-internal-serializables.js",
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
        index: 11589usize,
        id: "eaaf04e506270805",
        pattern: "^[a-zA-Z_$][\\w$]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/dot-notation.js",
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
        index: 10951usize,
        id: "031cee76f712223a",
        pattern: "^[$_a-z][\\w$]*(?:-[$_a-z][\\w$])*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/angular.js",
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
        index: 11651usize,
        id: "1e9528c17b4a1be9",
        pattern: "^[a-z][a-z\\d+\\-.]*:\\/\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/asset/AssetGenerator.js",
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
        index: 11578usize,
        id: "6b8a5b02b75b7d21",
        pattern: "^[a-zA-Z][a-zA-Z\\d+\\-.]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/asset/WebManifestParser.js",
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
        index: 11650usize,
        id: "6c58969c0ea27591",
        pattern: "^[a-z][a-z\\d+\\-.]*:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/runtime/baseUri.js",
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
        index: 11167usize,
        id: "8be016699e42bcda",
        pattern: "^[A-Z_][.\\w-]*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 10937usize,
        id: "d3003a9a4d2b434a",
        pattern: "^[\"']tailwindcss\\/.*?[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/codemods/css/analyze.ts",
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
        index: 9644usize,
        id: "ed30befd963c165e",
        pattern: "^([.-]|[^a-z0-9_-])+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssIcssExportDependency.js",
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
        index: 11275usize,
        id: "086c1be5496625b7",
        pattern: "^[\\s]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 11401usize,
        id: "1d228acecad30b45",
        pattern: "^[^a-zA-Z$_]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/cli/add/index.ts",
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
        index: 11337usize,
        id: "2366bdd7a625eb1f",
        pattern: "^[^-]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 11867usize,
        id: "290f764e57e85a36",
        pattern: "^\\D+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/upgrade/src/actions/install.ts",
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
        index: 12252usize,
        id: "29b5fe4e5875d875",
        pattern: "^\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/cookies.js",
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
        index: 11270usize,
        id: "32aa15a0b27b13f6",
        pattern: "^[\\s\\S]+",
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
        index: 11370usize,
        id: "bc3816e11041c54d",
        pattern: "^[^<?]+",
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
    fn setup_native_d814fbdf5fc874b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D814FBDF5FC874B0,
        GROUP_NAME,
        "count_javascript_pattern_d814fbdf5fc874b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d814fbdf5fc874b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d814fbdf5fc874b0)]
    fn native_d814fbdf5fc874b0(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d814fbdf5fc874b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d814fbdf5fc874b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D814FBDF5FC874B0,
        GROUP_NAME,
        "count_rust_pattern_d814fbdf5fc874b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d814fbdf5fc874b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d814fbdf5fc874b0)]
    fn rust_d814fbdf5fc874b0(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d814fbdf5fc874b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d814fbdf5fc874b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D814FBDF5FC874B0,
        GROUP_NAME,
        "count_rust_pattern_d814fbdf5fc874b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d814fbdf5fc874b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d814fbdf5fc874b0)]
    fn reference_d814fbdf5fc874b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d814fbdf5fc874b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fd807b92f3ff6c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FD807B92F3FF6C5,
        GROUP_NAME,
        "count_rust_leadingspace_n_r_4fd807b92f3ff6c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fd807b92f3ff6c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fd807b92f3ff6c5)]
    fn rust_4fd807b92f3ff6c5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fd807b92f3ff6c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd807b92f3ff6c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD807B92F3FF6C5,
        GROUP_NAME,
        "count_rust_leadingspace_n_r_4fd807b92f3ff6c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd807b92f3ff6c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd807b92f3ff6c5)]
    fn reference_4fd807b92f3ff6c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd807b92f3ff6c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dde95e114ac0dc94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DDE95E114AC0DC94,
        GROUP_NAME,
        "count_javascript_rootdir_dde95e114ac0dc94"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::space_run(args = (8usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::alternating(args = (10usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dde95e114ac0dc94)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dde95e114ac0dc94)]
    fn native_dde95e114ac0dc94(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dde95e114ac0dc94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dde95e114ac0dc94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDE95E114AC0DC94,
        GROUP_NAME,
        "count_rust_rootdir_dde95e114ac0dc94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dde95e114ac0dc94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dde95e114ac0dc94)]
    fn rust_dde95e114ac0dc94(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dde95e114ac0dc94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dde95e114ac0dc94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDE95E114AC0DC94,
        GROUP_NAME,
        "count_rust_rootdir_dde95e114ac0dc94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dde95e114ac0dc94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dde95e114ac0dc94)]
    fn reference_dde95e114ac0dc94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dde95e114ac0dc94"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a2c4025404d0182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A2C4025404D0182,
        GROUP_NAME,
        "count_javascript_x_s_4a2c4025404d0182"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a2c4025404d0182)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a2c4025404d0182)]
    fn native_4a2c4025404d0182(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a2c4025404d0182"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a2c4025404d0182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A2C4025404D0182, GROUP_NAME, "count_rust_x_s_4a2c4025404d0182")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a2c4025404d0182)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a2c4025404d0182)]
    fn rust_4a2c4025404d0182(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a2c4025404d0182"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a2c4025404d0182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A2C4025404D0182,
        GROUP_NAME,
        "count_rust_x_s_4a2c4025404d0182"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a2c4025404d0182)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a2c4025404d0182)]
    fn reference_4a2c4025404d0182(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a2c4025404d0182"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d1ac4477e25ed79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D1AC4477E25ED79,
        GROUP_NAME,
        "count_javascript_prettier_4d1ac4477e25ed79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d1ac4477e25ed79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d1ac4477e25ed79)]
    fn native_4d1ac4477e25ed79(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d1ac4477e25ed79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d1ac4477e25ed79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D1AC4477E25ED79,
        GROUP_NAME,
        "count_rust_prettier_4d1ac4477e25ed79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d1ac4477e25ed79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d1ac4477e25ed79)]
    fn rust_4d1ac4477e25ed79(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d1ac4477e25ed79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d1ac4477e25ed79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D1AC4477E25ED79,
        GROUP_NAME,
        "count_rust_prettier_4d1ac4477e25ed79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d1ac4477e25ed79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d1ac4477e25ed79)]
    fn reference_4d1ac4477e25ed79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d1ac4477e25ed79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cc0221a7317a49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CC0221A7317A49E,
        GROUP_NAME,
        "count_javascript_prettier_version_8cc0221a7317a49e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cc0221a7317a49e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cc0221a7317a49e)]
    fn native_8cc0221a7317a49e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cc0221a7317a49e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cc0221a7317a49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CC0221A7317A49E,
        GROUP_NAME,
        "count_rust_prettier_version_8cc0221a7317a49e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cc0221a7317a49e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cc0221a7317a49e)]
    fn rust_8cc0221a7317a49e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cc0221a7317a49e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cc0221a7317a49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CC0221A7317A49E,
        GROUP_NAME,
        "count_rust_prettier_version_8cc0221a7317a49e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cc0221a7317a49e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cc0221a7317a49e)]
    fn reference_8cc0221a7317a49e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cc0221a7317a49e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_655597b377671c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_655597B377671C34,
        GROUP_NAME,
        "count_javascript_node_655597b377671c34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_655597b377671c34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_655597b377671c34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_655597b377671c34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_655597b377671c34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_655597b377671c34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_655597b377671c34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_655597b377671c34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_655597b377671c34)]
    #[bench::space_run(args = (8usize), setup = setup_native_655597b377671c34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_655597b377671c34)]
    #[bench::alternating(args = (10usize), setup = setup_native_655597b377671c34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_655597b377671c34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_655597b377671c34)]
    fn native_655597b377671c34(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_655597b377671c34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_655597b377671c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_655597B377671C34, GROUP_NAME, "count_rust_node_655597b377671c34")]
    #[bench::empty(args = (0usize), setup = setup_rust_655597b377671c34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_655597b377671c34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_655597b377671c34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_655597b377671c34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_655597b377671c34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_655597b377671c34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_655597b377671c34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_655597b377671c34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_655597b377671c34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_655597b377671c34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_655597b377671c34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_655597b377671c34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_655597b377671c34)]
    fn rust_655597b377671c34(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_655597b377671c34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_655597b377671c34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_655597B377671C34,
        GROUP_NAME,
        "count_rust_node_655597b377671c34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_655597b377671c34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_655597b377671c34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_655597b377671c34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_655597b377671c34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_655597b377671c34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_655597b377671c34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_655597b377671c34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_655597b377671c34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_655597b377671c34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_655597b377671c34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_655597b377671c34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_655597b377671c34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_655597b377671c34)]
    fn reference_655597b377671c34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_655597b377671c34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79a4d677d2ccd530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79A4D677D2CCD530,
        GROUP_NAME,
        "count_javascript_returns_79a4d677d2ccd530"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::space_run(args = (8usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::alternating(args = (10usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79a4d677d2ccd530)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79a4d677d2ccd530)]
    fn native_79a4d677d2ccd530(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79a4d677d2ccd530"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79a4d677d2ccd530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79A4D677D2CCD530,
        GROUP_NAME,
        "count_rust_returns_79a4d677d2ccd530"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79a4d677d2ccd530)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79a4d677d2ccd530)]
    fn rust_79a4d677d2ccd530(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79a4d677d2ccd530"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79a4d677d2ccd530(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79A4D677D2CCD530,
        GROUP_NAME,
        "count_rust_returns_79a4d677d2ccd530"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79a4d677d2ccd530)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79a4d677d2ccd530)]
    fn reference_79a4d677d2ccd530(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79a4d677d2ccd530"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e02b45d03c61e39f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E02B45D03C61E39F,
        GROUP_NAME,
        "count_javascript_type_e02b45d03c61e39f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e02b45d03c61e39f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e02b45d03c61e39f)]
    fn native_e02b45d03c61e39f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e02b45d03c61e39f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e02b45d03c61e39f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E02B45D03C61E39F, GROUP_NAME, "count_rust_type_e02b45d03c61e39f")]
    #[bench::empty(args = (0usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e02b45d03c61e39f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e02b45d03c61e39f)]
    fn rust_e02b45d03c61e39f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e02b45d03c61e39f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e02b45d03c61e39f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E02B45D03C61E39F,
        GROUP_NAME,
        "count_rust_type_e02b45d03c61e39f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e02b45d03c61e39f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e02b45d03c61e39f)]
    fn reference_e02b45d03c61e39f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e02b45d03c61e39f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e15754355c2fa222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E15754355C2FA222,
        GROUP_NAME,
        "count_javascript_argument_e15754355c2fa222"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e15754355c2fa222)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e15754355c2fa222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e15754355c2fa222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e15754355c2fa222)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e15754355c2fa222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e15754355c2fa222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e15754355c2fa222)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e15754355c2fa222)]
    #[bench::space_run(args = (8usize), setup = setup_native_e15754355c2fa222)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e15754355c2fa222)]
    #[bench::alternating(args = (10usize), setup = setup_native_e15754355c2fa222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e15754355c2fa222)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e15754355c2fa222)]
    fn native_e15754355c2fa222(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e15754355c2fa222"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e15754355c2fa222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E15754355C2FA222,
        GROUP_NAME,
        "count_rust_argument_e15754355c2fa222"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e15754355c2fa222)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e15754355c2fa222)]
    fn rust_e15754355c2fa222(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e15754355c2fa222"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e15754355c2fa222(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E15754355C2FA222,
        GROUP_NAME,
        "count_rust_argument_e15754355c2fa222"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e15754355c2fa222)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e15754355c2fa222)]
    fn reference_e15754355c2fa222(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e15754355c2fa222"
        );
        std::hint::black_box(result)
    }
    fn setup_native_267095aba6095203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_267095ABA6095203,
        GROUP_NAME,
        "count_javascript_pattern_267095aba6095203"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_267095aba6095203)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_267095aba6095203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_267095aba6095203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_267095aba6095203)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_267095aba6095203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_267095aba6095203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_267095aba6095203)]
    #[bench::zero_run(args = (7usize), setup = setup_native_267095aba6095203)]
    #[bench::space_run(args = (8usize), setup = setup_native_267095aba6095203)]
    #[bench::newline_run(args = (9usize), setup = setup_native_267095aba6095203)]
    #[bench::alternating(args = (10usize), setup = setup_native_267095aba6095203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_267095aba6095203)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_267095aba6095203)]
    fn native_267095aba6095203(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_267095aba6095203"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_267095aba6095203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_267095ABA6095203,
        GROUP_NAME,
        "count_rust_pattern_267095aba6095203"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_267095aba6095203)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_267095aba6095203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_267095aba6095203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_267095aba6095203)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_267095aba6095203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_267095aba6095203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_267095aba6095203)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_267095aba6095203)]
    #[bench::space_run(args = (8usize), setup = setup_rust_267095aba6095203)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_267095aba6095203)]
    #[bench::alternating(args = (10usize), setup = setup_rust_267095aba6095203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_267095aba6095203)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_267095aba6095203)]
    fn rust_267095aba6095203(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_267095aba6095203"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_267095aba6095203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_267095ABA6095203,
        GROUP_NAME,
        "count_rust_pattern_267095aba6095203"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_267095aba6095203)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_267095aba6095203)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_267095aba6095203)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_267095aba6095203)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_267095aba6095203)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_267095aba6095203)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_267095aba6095203)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_267095aba6095203)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_267095aba6095203)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_267095aba6095203)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_267095aba6095203)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_267095aba6095203)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_267095aba6095203)]
    fn reference_267095aba6095203(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_267095aba6095203"
        );
        std::hint::black_box(result)
    }
    fn setup_native_636ee9620cbfd027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_636EE9620CBFD027,
        GROUP_NAME,
        "count_javascript_a_za_z_w_636ee9620cbfd027"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::zero_run(args = (7usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::space_run(args = (8usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::newline_run(args = (9usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::alternating(args = (10usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_636ee9620cbfd027)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_636ee9620cbfd027)]
    fn native_636ee9620cbfd027(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_636ee9620cbfd027"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_636ee9620cbfd027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_636EE9620CBFD027,
        GROUP_NAME,
        "count_rust_a_za_z_w_636ee9620cbfd027"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::space_run(args = (8usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::alternating(args = (10usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_636ee9620cbfd027)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_636ee9620cbfd027)]
    fn rust_636ee9620cbfd027(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_636ee9620cbfd027"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_636ee9620cbfd027(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_636EE9620CBFD027,
        GROUP_NAME,
        "count_rust_a_za_z_w_636ee9620cbfd027"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_636ee9620cbfd027)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_636ee9620cbfd027)]
    fn reference_636ee9620cbfd027(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_636ee9620cbfd027"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a1bc4d553f3eccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A1BC4D553F3ECCF,
        GROUP_NAME,
        "count_javascript_a_z_w_5a1bc4d553f3eccf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a1bc4d553f3eccf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a1bc4d553f3eccf)]
    fn native_5a1bc4d553f3eccf(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a1bc4d553f3eccf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a1bc4d553f3eccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5A1BC4D553F3ECCF, GROUP_NAME, "count_rust_a_z_w_5a1bc4d553f3eccf")]
    #[bench::empty(args = (0usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a1bc4d553f3eccf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a1bc4d553f3eccf)]
    fn rust_5a1bc4d553f3eccf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a1bc4d553f3eccf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a1bc4d553f3eccf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A1BC4D553F3ECCF,
        GROUP_NAME,
        "count_rust_a_z_w_5a1bc4d553f3eccf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a1bc4d553f3eccf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a1bc4d553f3eccf)]
    fn reference_5a1bc4d553f3eccf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a1bc4d553f3eccf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_697924eeb345a90c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_697924EEB345A90C,
        GROUP_NAME,
        "count_javascript_1_9_d_697924eeb345a90c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_697924eeb345a90c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_697924eeb345a90c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_697924eeb345a90c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_697924eeb345a90c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_697924eeb345a90c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_697924eeb345a90c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_697924eeb345a90c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_697924eeb345a90c)]
    #[bench::space_run(args = (8usize), setup = setup_native_697924eeb345a90c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_697924eeb345a90c)]
    #[bench::alternating(args = (10usize), setup = setup_native_697924eeb345a90c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_697924eeb345a90c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_697924eeb345a90c)]
    fn native_697924eeb345a90c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_697924eeb345a90c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_697924eeb345a90c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_697924EEB345A90C, GROUP_NAME, "count_rust_1_9_d_697924eeb345a90c")]
    #[bench::empty(args = (0usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_697924eeb345a90c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_697924eeb345a90c)]
    fn rust_697924eeb345a90c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_697924eeb345a90c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_697924eeb345a90c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_697924EEB345A90C,
        GROUP_NAME,
        "count_rust_1_9_d_697924eeb345a90c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_697924eeb345a90c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_697924eeb345a90c)]
    fn reference_697924eeb345a90c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_697924eeb345a90c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d124a2eecdd3706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D124A2EECDD3706,
        GROUP_NAME,
        "count_javascript_a_za_z_w_8d124a2eecdd3706"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d124a2eecdd3706)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d124a2eecdd3706)]
    fn native_8d124a2eecdd3706(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d124a2eecdd3706"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d124a2eecdd3706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D124A2EECDD3706,
        GROUP_NAME,
        "count_rust_a_za_z_w_8d124a2eecdd3706"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d124a2eecdd3706)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d124a2eecdd3706)]
    fn rust_8d124a2eecdd3706(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d124a2eecdd3706"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d124a2eecdd3706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D124A2EECDD3706,
        GROUP_NAME,
        "count_rust_a_za_z_w_8d124a2eecdd3706"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d124a2eecdd3706)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d124a2eecdd3706)]
    fn reference_8d124a2eecdd3706(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d124a2eecdd3706"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1bf4bb601a96a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1BF4BB601A96A09,
        GROUP_NAME,
        "count_javascript_a_za_z_w_b1bf4bb601a96a09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1bf4bb601a96a09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1bf4bb601a96a09)]
    fn native_b1bf4bb601a96a09(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1bf4bb601a96a09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1bf4bb601a96a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1BF4BB601A96A09,
        GROUP_NAME,
        "count_rust_a_za_z_w_b1bf4bb601a96a09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1bf4bb601a96a09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1bf4bb601a96a09)]
    fn rust_b1bf4bb601a96a09(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1bf4bb601a96a09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1bf4bb601a96a09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1BF4BB601A96A09,
        GROUP_NAME,
        "count_rust_a_za_z_w_b1bf4bb601a96a09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1bf4bb601a96a09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1bf4bb601a96a09)]
    fn reference_b1bf4bb601a96a09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1bf4bb601a96a09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b759a8b3a893a045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B759A8B3A893A045,
        GROUP_NAME,
        "count_javascript_a_za_z_w_b759a8b3a893a045"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::space_run(args = (8usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::alternating(args = (10usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b759a8b3a893a045)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b759a8b3a893a045)]
    fn native_b759a8b3a893a045(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b759a8b3a893a045"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b759a8b3a893a045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B759A8B3A893A045,
        GROUP_NAME,
        "count_rust_a_za_z_w_b759a8b3a893a045"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b759a8b3a893a045)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b759a8b3a893a045)]
    fn rust_b759a8b3a893a045(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b759a8b3a893a045"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b759a8b3a893a045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B759A8B3A893A045,
        GROUP_NAME,
        "count_rust_a_za_z_w_b759a8b3a893a045"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b759a8b3a893a045)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b759a8b3a893a045)]
    fn reference_b759a8b3a893a045(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b759a8b3a893a045"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaaf04e506270805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAAF04E506270805,
        GROUP_NAME,
        "count_javascript_a_za_z_w_eaaf04e506270805"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaaf04e506270805)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaaf04e506270805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaaf04e506270805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaaf04e506270805)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaaf04e506270805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaaf04e506270805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaaf04e506270805)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaaf04e506270805)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaaf04e506270805)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaaf04e506270805)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaaf04e506270805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaaf04e506270805)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaaf04e506270805)]
    fn native_eaaf04e506270805(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaaf04e506270805"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaaf04e506270805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAAF04E506270805,
        GROUP_NAME,
        "count_rust_a_za_z_w_eaaf04e506270805"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaaf04e506270805)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaaf04e506270805)]
    fn rust_eaaf04e506270805(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaaf04e506270805"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaaf04e506270805(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAAF04E506270805,
        GROUP_NAME,
        "count_rust_a_za_z_w_eaaf04e506270805"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaaf04e506270805)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaaf04e506270805)]
    fn reference_eaaf04e506270805(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaaf04e506270805"
        );
        std::hint::black_box(result)
    }
    fn setup_native_031cee76f712223a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_031CEE76F712223A,
        GROUP_NAME,
        "count_javascript_a_z_w_a_031cee76f712223a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_031cee76f712223a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_031cee76f712223a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_031cee76f712223a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_031cee76f712223a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_031cee76f712223a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_031cee76f712223a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_031cee76f712223a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_031cee76f712223a)]
    #[bench::space_run(args = (8usize), setup = setup_native_031cee76f712223a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_031cee76f712223a)]
    #[bench::alternating(args = (10usize), setup = setup_native_031cee76f712223a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_031cee76f712223a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_031cee76f712223a)]
    fn native_031cee76f712223a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_031cee76f712223a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_031cee76f712223a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_031CEE76F712223A,
        GROUP_NAME,
        "count_rust_a_z_w_a_031cee76f712223a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_031cee76f712223a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_031cee76f712223a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_031cee76f712223a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_031cee76f712223a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_031cee76f712223a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_031cee76f712223a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_031cee76f712223a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_031cee76f712223a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_031cee76f712223a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_031cee76f712223a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_031cee76f712223a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_031cee76f712223a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_031cee76f712223a)]
    fn rust_031cee76f712223a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_031cee76f712223a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_031cee76f712223a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_031CEE76F712223A,
        GROUP_NAME,
        "count_rust_a_z_w_a_031cee76f712223a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_031cee76f712223a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_031cee76f712223a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_031cee76f712223a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_031cee76f712223a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_031cee76f712223a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_031cee76f712223a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_031cee76f712223a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_031cee76f712223a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_031cee76f712223a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_031cee76f712223a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_031cee76f712223a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_031cee76f712223a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_031cee76f712223a)]
    fn reference_031cee76f712223a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_031cee76f712223a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e9528c17b4a1be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E9528C17B4A1BE9,
        GROUP_NAME,
        "count_javascript_a_z_a_z_1e9528c17b4a1be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e9528c17b4a1be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e9528c17b4a1be9)]
    fn native_1e9528c17b4a1be9(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e9528c17b4a1be9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e9528c17b4a1be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E9528C17B4A1BE9,
        GROUP_NAME,
        "count_rust_a_z_a_z_1e9528c17b4a1be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e9528c17b4a1be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e9528c17b4a1be9)]
    fn rust_1e9528c17b4a1be9(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e9528c17b4a1be9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e9528c17b4a1be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E9528C17B4A1BE9,
        GROUP_NAME,
        "count_rust_a_z_a_z_1e9528c17b4a1be9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e9528c17b4a1be9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e9528c17b4a1be9)]
    fn reference_1e9528c17b4a1be9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e9528c17b4a1be9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b8a5b02b75b7d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B8A5B02B75B7D21,
        GROUP_NAME,
        "count_javascript_a_za_z_a_6b8a5b02b75b7d21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b8a5b02b75b7d21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b8a5b02b75b7d21)]
    fn native_6b8a5b02b75b7d21(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b8a5b02b75b7d21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b8a5b02b75b7d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B8A5B02B75B7D21,
        GROUP_NAME,
        "count_rust_a_za_z_a_6b8a5b02b75b7d21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b8a5b02b75b7d21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b8a5b02b75b7d21)]
    fn rust_6b8a5b02b75b7d21(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b8a5b02b75b7d21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b8a5b02b75b7d21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B8A5B02B75B7D21,
        GROUP_NAME,
        "count_rust_a_za_z_a_6b8a5b02b75b7d21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b8a5b02b75b7d21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b8a5b02b75b7d21)]
    fn reference_6b8a5b02b75b7d21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b8a5b02b75b7d21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c58969c0ea27591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C58969C0EA27591,
        GROUP_NAME,
        "count_javascript_a_z_a_z_6c58969c0ea27591"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c58969c0ea27591)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c58969c0ea27591)]
    fn native_6c58969c0ea27591(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c58969c0ea27591"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c58969c0ea27591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C58969C0EA27591,
        GROUP_NAME,
        "count_rust_a_z_a_z_6c58969c0ea27591"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c58969c0ea27591)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c58969c0ea27591)]
    fn rust_6c58969c0ea27591(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c58969c0ea27591"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c58969c0ea27591(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C58969C0EA27591,
        GROUP_NAME,
        "count_rust_a_z_a_z_6c58969c0ea27591"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c58969c0ea27591)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c58969c0ea27591)]
    fn reference_6c58969c0ea27591(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c58969c0ea27591"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8be016699e42bcda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BE016699E42BCDA,
        GROUP_NAME,
        "count_javascript_a_z_w_8be016699e42bcda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8be016699e42bcda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8be016699e42bcda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8be016699e42bcda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8be016699e42bcda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8be016699e42bcda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8be016699e42bcda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8be016699e42bcda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8be016699e42bcda)]
    #[bench::space_run(args = (8usize), setup = setup_native_8be016699e42bcda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8be016699e42bcda)]
    #[bench::alternating(args = (10usize), setup = setup_native_8be016699e42bcda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8be016699e42bcda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8be016699e42bcda)]
    fn native_8be016699e42bcda(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8be016699e42bcda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8be016699e42bcda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BE016699E42BCDA, GROUP_NAME, "count_rust_a_z_w_8be016699e42bcda")]
    #[bench::empty(args = (0usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8be016699e42bcda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8be016699e42bcda)]
    fn rust_8be016699e42bcda(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8be016699e42bcda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8be016699e42bcda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BE016699E42BCDA,
        GROUP_NAME,
        "count_rust_a_z_w_8be016699e42bcda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8be016699e42bcda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8be016699e42bcda)]
    fn reference_8be016699e42bcda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8be016699e42bcda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3003a9a4d2b434a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3003A9A4D2B434A,
        GROUP_NAME,
        "count_javascript_tailwindcss_d3003a9a4d2b434a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3003a9a4d2b434a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3003a9a4d2b434a)]
    fn native_d3003a9a4d2b434a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3003a9a4d2b434a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3003a9a4d2b434a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3003A9A4D2B434A,
        GROUP_NAME,
        "count_rust_tailwindcss_d3003a9a4d2b434a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3003a9a4d2b434a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3003a9a4d2b434a)]
    fn rust_d3003a9a4d2b434a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3003a9a4d2b434a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3003a9a4d2b434a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3003A9A4D2B434A,
        GROUP_NAME,
        "count_rust_tailwindcss_d3003a9a4d2b434a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3003a9a4d2b434a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3003a9a4d2b434a)]
    fn reference_d3003a9a4d2b434a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3003a9a4d2b434a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed30befd963c165e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED30BEFD963C165E,
        GROUP_NAME,
        "count_rust_a_z0_9_ed30befd963c165e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed30befd963c165e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed30befd963c165e)]
    fn rust_ed30befd963c165e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed30befd963c165e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed30befd963c165e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED30BEFD963C165E,
        GROUP_NAME,
        "count_rust_a_z0_9_ed30befd963c165e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed30befd963c165e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed30befd963c165e)]
    fn reference_ed30befd963c165e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed30befd963c165e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_086c1be5496625b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_086C1BE5496625B7,
        GROUP_NAME,
        "count_javascript_s_086c1be5496625b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_086c1be5496625b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_086c1be5496625b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_086c1be5496625b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_086c1be5496625b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_086c1be5496625b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_086c1be5496625b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_086c1be5496625b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_086c1be5496625b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_086c1be5496625b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_086c1be5496625b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_086c1be5496625b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_086c1be5496625b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_086c1be5496625b7)]
    fn native_086c1be5496625b7(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_086c1be5496625b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_086c1be5496625b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_086C1BE5496625B7, GROUP_NAME, "count_rust_s_086c1be5496625b7")]
    #[bench::empty(args = (0usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_086c1be5496625b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_086c1be5496625b7)]
    fn rust_086c1be5496625b7(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_086c1be5496625b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_086c1be5496625b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_086C1BE5496625B7,
        GROUP_NAME,
        "count_rust_s_086c1be5496625b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_086c1be5496625b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_086c1be5496625b7)]
    fn reference_086c1be5496625b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_086c1be5496625b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d228acecad30b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D228ACECAD30B45,
        GROUP_NAME,
        "count_rust_a_za_z_1d228acecad30b45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d228acecad30b45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d228acecad30b45)]
    fn rust_1d228acecad30b45(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d228acecad30b45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d228acecad30b45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D228ACECAD30B45,
        GROUP_NAME,
        "count_rust_a_za_z_1d228acecad30b45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d228acecad30b45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d228acecad30b45)]
    fn reference_1d228acecad30b45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d228acecad30b45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2366bdd7a625eb1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2366BDD7A625EB1F,
        GROUP_NAME,
        "count_rust_pattern_2366bdd7a625eb1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2366bdd7a625eb1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2366bdd7a625eb1f)]
    fn rust_2366bdd7a625eb1f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2366bdd7a625eb1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2366bdd7a625eb1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2366BDD7A625EB1F,
        GROUP_NAME,
        "count_rust_pattern_2366bdd7a625eb1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2366bdd7a625eb1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2366bdd7a625eb1f)]
    fn reference_2366bdd7a625eb1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2366bdd7a625eb1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_290f764e57e85a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_290F764E57E85A36,
        GROUP_NAME,
        "count_javascript_d_290f764e57e85a36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_290f764e57e85a36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_290f764e57e85a36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_290f764e57e85a36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_290f764e57e85a36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_290f764e57e85a36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_290f764e57e85a36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_290f764e57e85a36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_290f764e57e85a36)]
    #[bench::space_run(args = (8usize), setup = setup_native_290f764e57e85a36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_290f764e57e85a36)]
    #[bench::alternating(args = (10usize), setup = setup_native_290f764e57e85a36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_290f764e57e85a36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_290f764e57e85a36)]
    fn native_290f764e57e85a36(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_290f764e57e85a36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_290f764e57e85a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_290F764E57E85A36, GROUP_NAME, "count_rust_d_290f764e57e85a36")]
    #[bench::empty(args = (0usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_290f764e57e85a36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_290f764e57e85a36)]
    fn rust_290f764e57e85a36(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_290f764e57e85a36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_290f764e57e85a36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_290F764E57E85A36,
        GROUP_NAME,
        "count_rust_d_290f764e57e85a36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_290f764e57e85a36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_290f764e57e85a36)]
    fn reference_290f764e57e85a36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_290f764e57e85a36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29b5fe4e5875d875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29B5FE4E5875D875,
        GROUP_NAME,
        "count_javascript_s_29b5fe4e5875d875"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::space_run(args = (8usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::alternating(args = (10usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29b5fe4e5875d875)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29b5fe4e5875d875)]
    fn native_29b5fe4e5875d875(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29b5fe4e5875d875"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29b5fe4e5875d875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_29B5FE4E5875D875, GROUP_NAME, "count_rust_s_29b5fe4e5875d875")]
    #[bench::empty(args = (0usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29b5fe4e5875d875)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29b5fe4e5875d875)]
    fn rust_29b5fe4e5875d875(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29b5fe4e5875d875"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29b5fe4e5875d875(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29B5FE4E5875D875,
        GROUP_NAME,
        "count_rust_s_29b5fe4e5875d875"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29b5fe4e5875d875)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29b5fe4e5875d875)]
    fn reference_29b5fe4e5875d875(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29b5fe4e5875d875"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32aa15a0b27b13f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32AA15A0B27B13F6,
        GROUP_NAME,
        "count_javascript_s_s_32aa15a0b27b13f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32aa15a0b27b13f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32aa15a0b27b13f6)]
    fn native_32aa15a0b27b13f6(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32aa15a0b27b13f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32aa15a0b27b13f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_32AA15A0B27B13F6, GROUP_NAME, "count_rust_s_s_32aa15a0b27b13f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32aa15a0b27b13f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32aa15a0b27b13f6)]
    fn rust_32aa15a0b27b13f6(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32aa15a0b27b13f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32aa15a0b27b13f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32AA15A0B27B13F6,
        GROUP_NAME,
        "count_rust_s_s_32aa15a0b27b13f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32aa15a0b27b13f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32aa15a0b27b13f6)]
    fn reference_32aa15a0b27b13f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32aa15a0b27b13f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc3816e11041c54d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC3816E11041C54D,
        GROUP_NAME,
        "count_rust_pattern_bc3816e11041c54d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc3816e11041c54d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc3816e11041c54d)]
    fn rust_bc3816e11041c54d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc3816e11041c54d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc3816e11041c54d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC3816E11041C54D,
        GROUP_NAME,
        "count_rust_pattern_bc3816e11041c54d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc3816e11041c54d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc3816e11041c54d)]
    fn reference_bc3816e11041c54d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc3816e11041c54d"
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
                criterion::BenchmarkId::new(NATIVE_D814FBDF5FC874B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d814fbdf5fc874b0(regime);
                    bencher.iter(|| native_d814fbdf5fc874b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D814FBDF5FC874B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d814fbdf5fc874b0(regime);
                    bencher.iter(|| rust_d814fbdf5fc874b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D814FBDF5FC874B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d814fbdf5fc874b0(regime);
                    bencher.iter(|| reference_d814fbdf5fc874b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FD807B92F3FF6C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fd807b92f3ff6c5(regime);
                    bencher.iter(|| rust_4fd807b92f3ff6c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD807B92F3FF6C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd807b92f3ff6c5(regime);
                    bencher.iter(|| reference_4fd807b92f3ff6c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DDE95E114AC0DC94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dde95e114ac0dc94(regime);
                    bencher.iter(|| native_dde95e114ac0dc94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDE95E114AC0DC94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dde95e114ac0dc94(regime);
                    bencher.iter(|| rust_dde95e114ac0dc94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDE95E114AC0DC94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dde95e114ac0dc94(regime);
                    bencher.iter(|| reference_dde95e114ac0dc94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A2C4025404D0182.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a2c4025404d0182(regime);
                    bencher.iter(|| native_4a2c4025404d0182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A2C4025404D0182.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a2c4025404d0182(regime);
                    bencher.iter(|| rust_4a2c4025404d0182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A2C4025404D0182.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a2c4025404d0182(regime);
                    bencher.iter(|| reference_4a2c4025404d0182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D1AC4477E25ED79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d1ac4477e25ed79(regime);
                    bencher.iter(|| native_4d1ac4477e25ed79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D1AC4477E25ED79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d1ac4477e25ed79(regime);
                    bencher.iter(|| rust_4d1ac4477e25ed79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D1AC4477E25ED79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d1ac4477e25ed79(regime);
                    bencher.iter(|| reference_4d1ac4477e25ed79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CC0221A7317A49E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cc0221a7317a49e(regime);
                    bencher.iter(|| native_8cc0221a7317a49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CC0221A7317A49E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cc0221a7317a49e(regime);
                    bencher.iter(|| rust_8cc0221a7317a49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CC0221A7317A49E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cc0221a7317a49e(regime);
                    bencher.iter(|| reference_8cc0221a7317a49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_655597B377671C34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_655597b377671c34(regime);
                    bencher.iter(|| native_655597b377671c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_655597B377671C34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_655597b377671c34(regime);
                    bencher.iter(|| rust_655597b377671c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_655597B377671C34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_655597b377671c34(regime);
                    bencher.iter(|| reference_655597b377671c34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79A4D677D2CCD530.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79a4d677d2ccd530(regime);
                    bencher.iter(|| native_79a4d677d2ccd530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79A4D677D2CCD530.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79a4d677d2ccd530(regime);
                    bencher.iter(|| rust_79a4d677d2ccd530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79A4D677D2CCD530.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79a4d677d2ccd530(regime);
                    bencher.iter(|| reference_79a4d677d2ccd530(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E02B45D03C61E39F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e02b45d03c61e39f(regime);
                    bencher.iter(|| native_e02b45d03c61e39f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E02B45D03C61E39F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e02b45d03c61e39f(regime);
                    bencher.iter(|| rust_e02b45d03c61e39f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E02B45D03C61E39F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e02b45d03c61e39f(regime);
                    bencher.iter(|| reference_e02b45d03c61e39f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E15754355C2FA222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e15754355c2fa222(regime);
                    bencher.iter(|| native_e15754355c2fa222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E15754355C2FA222.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e15754355c2fa222(regime);
                    bencher.iter(|| rust_e15754355c2fa222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E15754355C2FA222.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e15754355c2fa222(regime);
                    bencher.iter(|| reference_e15754355c2fa222(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_267095ABA6095203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_267095aba6095203(regime);
                    bencher.iter(|| native_267095aba6095203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_267095ABA6095203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_267095aba6095203(regime);
                    bencher.iter(|| rust_267095aba6095203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_267095ABA6095203.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_267095aba6095203(regime);
                    bencher.iter(|| reference_267095aba6095203(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_636EE9620CBFD027.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_636ee9620cbfd027(regime);
                    bencher.iter(|| native_636ee9620cbfd027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_636EE9620CBFD027.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_636ee9620cbfd027(regime);
                    bencher.iter(|| rust_636ee9620cbfd027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_636EE9620CBFD027.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_636ee9620cbfd027(regime);
                    bencher.iter(|| reference_636ee9620cbfd027(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A1BC4D553F3ECCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a1bc4d553f3eccf(regime);
                    bencher.iter(|| native_5a1bc4d553f3eccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A1BC4D553F3ECCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a1bc4d553f3eccf(regime);
                    bencher.iter(|| rust_5a1bc4d553f3eccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A1BC4D553F3ECCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a1bc4d553f3eccf(regime);
                    bencher.iter(|| reference_5a1bc4d553f3eccf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_697924EEB345A90C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_697924eeb345a90c(regime);
                    bencher.iter(|| native_697924eeb345a90c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_697924EEB345A90C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_697924eeb345a90c(regime);
                    bencher.iter(|| rust_697924eeb345a90c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_697924EEB345A90C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_697924eeb345a90c(regime);
                    bencher.iter(|| reference_697924eeb345a90c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D124A2EECDD3706.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d124a2eecdd3706(regime);
                    bencher.iter(|| native_8d124a2eecdd3706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D124A2EECDD3706.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d124a2eecdd3706(regime);
                    bencher.iter(|| rust_8d124a2eecdd3706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D124A2EECDD3706.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d124a2eecdd3706(regime);
                    bencher.iter(|| reference_8d124a2eecdd3706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1BF4BB601A96A09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1bf4bb601a96a09(regime);
                    bencher.iter(|| native_b1bf4bb601a96a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1BF4BB601A96A09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1bf4bb601a96a09(regime);
                    bencher.iter(|| rust_b1bf4bb601a96a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1BF4BB601A96A09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1bf4bb601a96a09(regime);
                    bencher.iter(|| reference_b1bf4bb601a96a09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B759A8B3A893A045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b759a8b3a893a045(regime);
                    bencher.iter(|| native_b759a8b3a893a045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B759A8B3A893A045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b759a8b3a893a045(regime);
                    bencher.iter(|| rust_b759a8b3a893a045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B759A8B3A893A045.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b759a8b3a893a045(regime);
                    bencher.iter(|| reference_b759a8b3a893a045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAAF04E506270805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaaf04e506270805(regime);
                    bencher.iter(|| native_eaaf04e506270805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAAF04E506270805.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaaf04e506270805(regime);
                    bencher.iter(|| rust_eaaf04e506270805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAAF04E506270805.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaaf04e506270805(regime);
                    bencher.iter(|| reference_eaaf04e506270805(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_031CEE76F712223A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_031cee76f712223a(regime);
                    bencher.iter(|| native_031cee76f712223a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_031CEE76F712223A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_031cee76f712223a(regime);
                    bencher.iter(|| rust_031cee76f712223a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_031CEE76F712223A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_031cee76f712223a(regime);
                    bencher.iter(|| reference_031cee76f712223a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E9528C17B4A1BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e9528c17b4a1be9(regime);
                    bencher.iter(|| native_1e9528c17b4a1be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E9528C17B4A1BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e9528c17b4a1be9(regime);
                    bencher.iter(|| rust_1e9528c17b4a1be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E9528C17B4A1BE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e9528c17b4a1be9(regime);
                    bencher.iter(|| reference_1e9528c17b4a1be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B8A5B02B75B7D21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b8a5b02b75b7d21(regime);
                    bencher.iter(|| native_6b8a5b02b75b7d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B8A5B02B75B7D21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b8a5b02b75b7d21(regime);
                    bencher.iter(|| rust_6b8a5b02b75b7d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B8A5B02B75B7D21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b8a5b02b75b7d21(regime);
                    bencher.iter(|| reference_6b8a5b02b75b7d21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C58969C0EA27591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c58969c0ea27591(regime);
                    bencher.iter(|| native_6c58969c0ea27591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C58969C0EA27591.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c58969c0ea27591(regime);
                    bencher.iter(|| rust_6c58969c0ea27591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C58969C0EA27591.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c58969c0ea27591(regime);
                    bencher.iter(|| reference_6c58969c0ea27591(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BE016699E42BCDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8be016699e42bcda(regime);
                    bencher.iter(|| native_8be016699e42bcda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BE016699E42BCDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8be016699e42bcda(regime);
                    bencher.iter(|| rust_8be016699e42bcda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BE016699E42BCDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8be016699e42bcda(regime);
                    bencher.iter(|| reference_8be016699e42bcda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3003A9A4D2B434A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3003a9a4d2b434a(regime);
                    bencher.iter(|| native_d3003a9a4d2b434a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3003A9A4D2B434A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3003a9a4d2b434a(regime);
                    bencher.iter(|| rust_d3003a9a4d2b434a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3003A9A4D2B434A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3003a9a4d2b434a(regime);
                    bencher.iter(|| reference_d3003a9a4d2b434a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED30BEFD963C165E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed30befd963c165e(regime);
                    bencher.iter(|| rust_ed30befd963c165e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED30BEFD963C165E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed30befd963c165e(regime);
                    bencher.iter(|| reference_ed30befd963c165e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_086C1BE5496625B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_086c1be5496625b7(regime);
                    bencher.iter(|| native_086c1be5496625b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_086C1BE5496625B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_086c1be5496625b7(regime);
                    bencher.iter(|| rust_086c1be5496625b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_086C1BE5496625B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_086c1be5496625b7(regime);
                    bencher.iter(|| reference_086c1be5496625b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D228ACECAD30B45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d228acecad30b45(regime);
                    bencher.iter(|| rust_1d228acecad30b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D228ACECAD30B45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d228acecad30b45(regime);
                    bencher.iter(|| reference_1d228acecad30b45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2366BDD7A625EB1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2366bdd7a625eb1f(regime);
                    bencher.iter(|| rust_2366bdd7a625eb1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2366BDD7A625EB1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2366bdd7a625eb1f(regime);
                    bencher.iter(|| reference_2366bdd7a625eb1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_290F764E57E85A36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_290f764e57e85a36(regime);
                    bencher.iter(|| native_290f764e57e85a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_290F764E57E85A36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_290f764e57e85a36(regime);
                    bencher.iter(|| rust_290f764e57e85a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_290F764E57E85A36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_290f764e57e85a36(regime);
                    bencher.iter(|| reference_290f764e57e85a36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29B5FE4E5875D875.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29b5fe4e5875d875(regime);
                    bencher.iter(|| native_29b5fe4e5875d875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29B5FE4E5875D875.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29b5fe4e5875d875(regime);
                    bencher.iter(|| rust_29b5fe4e5875d875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29B5FE4E5875D875.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29b5fe4e5875d875(regime);
                    bencher.iter(|| reference_29b5fe4e5875d875(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32AA15A0B27B13F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32aa15a0b27b13f6(regime);
                    bencher.iter(|| native_32aa15a0b27b13f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32AA15A0B27B13F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32aa15a0b27b13f6(regime);
                    bencher.iter(|| rust_32aa15a0b27b13f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32AA15A0B27B13F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32aa15a0b27b13f6(regime);
                    bencher.iter(|| reference_32aa15a0b27b13f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC3816E11041C54D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc3816e11041c54d(regime);
                    bencher.iter(|| rust_bc3816e11041c54d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC3816E11041C54D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc3816e11041c54d(regime);
                    bencher.iter(|| reference_bc3816e11041c54d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D814FBDF5FC874B0 , RUST_D814FBDF5FC874B0 , REFERENCE_D814FBDF5FC874B0 , RUST_4FD807B92F3FF6C5 , REFERENCE_4FD807B92F3FF6C5 , NATIVE_DDE95E114AC0DC94 , RUST_DDE95E114AC0DC94 , REFERENCE_DDE95E114AC0DC94 , NATIVE_4A2C4025404D0182 , RUST_4A2C4025404D0182 , REFERENCE_4A2C4025404D0182 , NATIVE_4D1AC4477E25ED79 , RUST_4D1AC4477E25ED79 , REFERENCE_4D1AC4477E25ED79 , NATIVE_8CC0221A7317A49E , RUST_8CC0221A7317A49E , REFERENCE_8CC0221A7317A49E , NATIVE_655597B377671C34 , RUST_655597B377671C34 , REFERENCE_655597B377671C34 , NATIVE_79A4D677D2CCD530 , RUST_79A4D677D2CCD530 , REFERENCE_79A4D677D2CCD530 , NATIVE_E02B45D03C61E39F , RUST_E02B45D03C61E39F , REFERENCE_E02B45D03C61E39F , NATIVE_E15754355C2FA222 , RUST_E15754355C2FA222 , REFERENCE_E15754355C2FA222 , NATIVE_267095ABA6095203 , RUST_267095ABA6095203 , REFERENCE_267095ABA6095203 , NATIVE_636EE9620CBFD027 , RUST_636EE9620CBFD027 , REFERENCE_636EE9620CBFD027 , NATIVE_5A1BC4D553F3ECCF , RUST_5A1BC4D553F3ECCF , REFERENCE_5A1BC4D553F3ECCF , NATIVE_697924EEB345A90C , RUST_697924EEB345A90C , REFERENCE_697924EEB345A90C , NATIVE_8D124A2EECDD3706 , RUST_8D124A2EECDD3706 , REFERENCE_8D124A2EECDD3706 , NATIVE_B1BF4BB601A96A09 , RUST_B1BF4BB601A96A09 , REFERENCE_B1BF4BB601A96A09 , NATIVE_B759A8B3A893A045 , RUST_B759A8B3A893A045 , REFERENCE_B759A8B3A893A045 , NATIVE_EAAF04E506270805 , RUST_EAAF04E506270805 , REFERENCE_EAAF04E506270805 , NATIVE_031CEE76F712223A , RUST_031CEE76F712223A , REFERENCE_031CEE76F712223A , NATIVE_1E9528C17B4A1BE9 , RUST_1E9528C17B4A1BE9 , REFERENCE_1E9528C17B4A1BE9 , NATIVE_6B8A5B02B75B7D21 , RUST_6B8A5B02B75B7D21 , REFERENCE_6B8A5B02B75B7D21 , NATIVE_6C58969C0EA27591 , RUST_6C58969C0EA27591 , REFERENCE_6C58969C0EA27591 , NATIVE_8BE016699E42BCDA , RUST_8BE016699E42BCDA , REFERENCE_8BE016699E42BCDA , NATIVE_D3003A9A4D2B434A , RUST_D3003A9A4D2B434A , REFERENCE_D3003A9A4D2B434A , RUST_ED30BEFD963C165E , REFERENCE_ED30BEFD963C165E , NATIVE_086C1BE5496625B7 , RUST_086C1BE5496625B7 , REFERENCE_086C1BE5496625B7 , RUST_1D228ACECAD30B45 , REFERENCE_1D228ACECAD30B45 , RUST_2366BDD7A625EB1F , REFERENCE_2366BDD7A625EB1F , NATIVE_290F764E57E85A36 , RUST_290F764E57E85A36 , REFERENCE_290F764E57E85A36 , NATIVE_29B5FE4E5875D875 , RUST_29B5FE4E5875D875 , REFERENCE_29B5FE4E5875D875 , NATIVE_32AA15A0B27B13F6 , RUST_32AA15A0B27B13F6 , REFERENCE_32AA15A0B27B13F6 , RUST_BC3816E11041C54D , REFERENCE_BC3816E11041C54D] , } , } ,);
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
