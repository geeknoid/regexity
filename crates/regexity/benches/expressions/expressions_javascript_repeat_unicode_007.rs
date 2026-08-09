//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_007";
regexity::regex!(Native0, ",\\s+", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ",\\s+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "compare\\/[^)]+", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "compare\\/[^)]+", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "temp\\d+", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "temp\\d+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\?[^:]+", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\?[^:]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "T.+", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "T.+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "tab=js-\\w+", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "tab=js-\\w+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<<REPO_ROOT>>[^\\s()\"']+", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<<REPO_ROOT>>[^\\s()\"']+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "readonly\\s+", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "readonly\\s+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "```\\w+", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "```\\w+", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\$\\d+", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\$\\d+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, ":\\d+", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, ":\\d+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "from\\s+['\"](\\$lib\\/[^'\"]+)['\"]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "from\\s+['\"](\\$lib\\/[^'\"]+)['\"]",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "from\\s+['\"](\\$app\\/[^'\"]+)['\"]",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "from\\s+['\"](\\$app\\/[^'\"]+)['\"]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ":--\\S+\\s+", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ":--\\S+\\s+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\/npm\\/cli\\/compare\\/v[\\w.-]+\\.\\.\\.v([\\w.-]+)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\/npm\\/cli\\/compare\\/v[\\w.-]+\\.\\.\\.v([\\w.-]+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\{@render\\s+children\\(\\)\\}",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\{@render\\s+children\\(\\)\\}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, " layer\\([^)]+\\)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, " layer\\([^)]+\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(.+\\)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(.+\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, ">\\s+<", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, ">\\s+<", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\$\\{[^}]+\\}", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\$\\{[^}]+\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\[[^\\]]+\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\[[^\\]]+\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\/\\*\\$vite\\$:\\d+\\*\\/",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\/\\*\\$vite\\$:\\d+\\*\\/", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "<[^>\\s]+>", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "<[^>\\s]+>", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\{@render\\s+children\\?\\.\\(\\)\\}",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\{@render\\s+children\\?\\.\\(\\)\\}",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[[^\\]]+\\]:", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[[^\\]]+\\]:", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "%%-template-[^%]+-%%", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "%%-template-[^%]+-%%", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\[\\.\\.\\.[^\\]]+\\].+", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\[\\.\\.\\.[^\\]]+\\].+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "new[\\w]+\\.[\\w]+options\\(\\)",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "new[\\w]+\\.[\\w]+options\\(\\)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "export\\s+const\\s+components\\s*=",
    dialect = JavaScript
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "export\\s+const\\s+components\\s*=", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "export\\s+const\\s+partial\\s*=\\s*true",
    dialect = JavaScript
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "export\\s+const\\s+partial\\s*=\\s*true",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\[[^\\]]+\\]:.*", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\[[^\\]]+\\]:.*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "<[^>]+>[^<]*<\\/", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "<[^>]+>[^<]*<\\/", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3280usize,
        id: "0c61169531b7db9b",
        pattern: ",\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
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
        index: 13158usize,
        id: "3d737f775b978ac7",
        pattern: "compare\\/[^)]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/scripts/mergeChangelog.ts",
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
        index: 13802usize,
        id: "44ab2c9c74d8d7fc",
        pattern: "temp\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/prefer-named-capture-group.js",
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
        index: 6933usize,
        id: "4e4deb7751eb03bd",
        pattern: "\\?[^:]+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/internal/client/dev/debug.js",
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
        index: 5183usize,
        id: "6c2c3719e167e154",
        pattern: "T.+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/scripts/draft-blog-post.js",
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
        index: 13797usize,
        id: "7d79f804ab3c5973",
        pattern: "tab=js-\\w+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 4287usize,
        id: "910420051c326726",
        pattern: "<<REPO_ROOT>>[^\\s()\"']+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/e2e/Utils.ts",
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
        index: 13688usize,
        id: "9942ca051b84c257",
        pattern: "readonly\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tools/scripts/tsc/generate-ts-ast.ts",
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
        index: 13043usize,
        id: "c38ea6883b876c7b",
        pattern: "```\\w+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/generate_types/index.js",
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
        index: 6301usize,
        id: "daddf7f7b0d0c64a",
        pattern: "\\$\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 3728usize,
        id: "db9e1b4ee74c4faa",
        pattern: ":\\d+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/errors/dev/utils.ts",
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
        index: 13304usize,
        id: "3161d47debeb304c",
        pattern: "from\\s+['\"](\\$lib\\/[^'\"]+)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 13303usize,
        id: "5767afd31eefdba4",
        pattern: "from\\s+['\"](\\$app\\/[^'\"]+)['\"]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 3722usize,
        id: "c13dd4f60a269957",
        pattern: ":--\\S+\\s+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/parser-postcss.js",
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
        index: 6890usize,
        id: "e65ff159358d7be4",
        pattern: "\\/npm\\/cli\\/compare\\/v[\\w.-]+\\.\\.\\.v([\\w.-]+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/scripts/create-node-pr.js",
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
        index: 8482usize,
        id: "08c3302bc10a0215",
        pattern: "\\{@render\\s+children\\(\\)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 238usize,
        id: "0bd39238d428f5d3",
        pattern: " layer\\([^)]+\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-upgrade/src/index.ts",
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
        index: 6500usize,
        id: "642074901944d1b1",
        pattern: "\\(.+\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/reactivity/media-query.js",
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
        index: 4513usize,
        id: "6bf43404fce04e2b",
        pattern: ">\\s+<",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/asset.ts",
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
        index: 6318usize,
        id: "7116e85eff366627",
        pattern: "\\$\\{[^}]+\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-template-curly-in-string.js",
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
        index: 7407usize,
        id: "906fb9e4b467650d",
        pattern: "\\[[^\\]]+\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 6856usize,
        id: "a86f8ed218139020",
        pattern: "\\/\\*\\$vite\\$:\\d+\\*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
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
        index: 4306usize,
        id: "bc11acfe1ee918e1",
        pattern: "<[^>\\s]+>",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 8483usize,
        id: "d2c3cc9e85ed99fa",
        pattern: "\\{@render\\s+children\\?\\.\\(\\)\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/playgrounds/sandbox/scripts/download.js",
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
        index: 7408usize,
        id: "d53e169e8bb0fc75",
        pattern: "\\[[^\\]]+\\]:",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 345usize,
        id: "f60a35d60c56b016",
        pattern: "%%-template-[^%]+-%%",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/doclint/api_parser.js",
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
        index: 7415usize,
        id: "2f014cebdfabac40",
        pattern: "\\[\\.\\.\\.[^\\]]+\\].+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/segment.ts",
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
        index: 13578usize,
        id: "d5d8f1c7af0c3c4c",
        pattern: "new[\\w]+\\.[\\w]+options\\(\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/locatorParser.ts",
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
        index: 13259usize,
        id: "6286c3a39162b658",
        pattern: "export\\s+const\\s+components\\s*=",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/rehype-optimize-static.ts",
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
        index: 13260usize,
        id: "2d5389ef3dafc3e6",
        pattern: "export\\s+const\\s+partial\\s*=\\s*true",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/rehype-apply-frontmatter-export.ts",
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
        index: 7409usize,
        id: "dbda78a447d2f631",
        pattern: "\\[[^\\]]+\\]:.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/utils/markdown.js",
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
        index: 4310usize,
        id: "222ed62f629c7387",
        pattern: "<[^>]+>[^<]*<\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/trace-viewer/src/ui/networkResourceDetails.tsx",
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
    fn setup_native_0c61169531b7db9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C61169531B7DB9B,
        GROUP_NAME,
        "count_javascript_s_0c61169531b7db9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c61169531b7db9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c61169531b7db9b)]
    fn native_0c61169531b7db9b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c61169531b7db9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c61169531b7db9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0C61169531B7DB9B, GROUP_NAME, "count_rust_s_0c61169531b7db9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c61169531b7db9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c61169531b7db9b)]
    fn rust_0c61169531b7db9b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c61169531b7db9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c61169531b7db9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C61169531B7DB9B,
        GROUP_NAME,
        "count_rust_s_0c61169531b7db9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c61169531b7db9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c61169531b7db9b)]
    fn reference_0c61169531b7db9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c61169531b7db9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d737f775b978ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D737F775B978AC7,
        GROUP_NAME,
        "count_rust_compare_3d737f775b978ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d737f775b978ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d737f775b978ac7)]
    fn rust_3d737f775b978ac7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d737f775b978ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d737f775b978ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D737F775B978AC7,
        GROUP_NAME,
        "count_rust_compare_3d737f775b978ac7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d737f775b978ac7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d737f775b978ac7)]
    fn reference_3d737f775b978ac7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d737f775b978ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44ab2c9c74d8d7fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44AB2C9C74D8D7FC,
        GROUP_NAME,
        "count_javascript_temp_d_44ab2c9c74d8d7fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44ab2c9c74d8d7fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44ab2c9c74d8d7fc)]
    fn native_44ab2c9c74d8d7fc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44ab2c9c74d8d7fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44ab2c9c74d8d7fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44AB2C9C74D8D7FC,
        GROUP_NAME,
        "count_rust_temp_d_44ab2c9c74d8d7fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44ab2c9c74d8d7fc)]
    fn rust_44ab2c9c74d8d7fc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44ab2c9c74d8d7fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44ab2c9c74d8d7fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44AB2C9C74D8D7FC,
        GROUP_NAME,
        "count_rust_temp_d_44ab2c9c74d8d7fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44ab2c9c74d8d7fc)]
    fn reference_44ab2c9c74d8d7fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44ab2c9c74d8d7fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4deb7751eb03bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E4DEB7751EB03BD,
        GROUP_NAME,
        "count_rust_pattern_4e4deb7751eb03bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4deb7751eb03bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4deb7751eb03bd)]
    fn rust_4e4deb7751eb03bd(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4deb7751eb03bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4deb7751eb03bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4DEB7751EB03BD,
        GROUP_NAME,
        "count_rust_pattern_4e4deb7751eb03bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4deb7751eb03bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4deb7751eb03bd)]
    fn reference_4e4deb7751eb03bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4deb7751eb03bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c2c3719e167e154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C2C3719E167E154,
        GROUP_NAME,
        "count_javascript_t_6c2c3719e167e154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c2c3719e167e154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c2c3719e167e154)]
    fn native_6c2c3719e167e154(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c2c3719e167e154"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c2c3719e167e154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C2C3719E167E154, GROUP_NAME, "count_rust_t_6c2c3719e167e154")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c2c3719e167e154)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c2c3719e167e154)]
    fn rust_6c2c3719e167e154(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c2c3719e167e154"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c2c3719e167e154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C2C3719E167E154,
        GROUP_NAME,
        "count_rust_t_6c2c3719e167e154"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c2c3719e167e154)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c2c3719e167e154)]
    fn reference_6c2c3719e167e154(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c2c3719e167e154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d79f804ab3c5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D79F804AB3C5973,
        GROUP_NAME,
        "count_javascript_tab_js_w_7d79f804ab3c5973"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d79f804ab3c5973)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d79f804ab3c5973)]
    fn native_7d79f804ab3c5973(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d79f804ab3c5973"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d79f804ab3c5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D79F804AB3C5973,
        GROUP_NAME,
        "count_rust_tab_js_w_7d79f804ab3c5973"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d79f804ab3c5973)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d79f804ab3c5973)]
    fn rust_7d79f804ab3c5973(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d79f804ab3c5973"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d79f804ab3c5973(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D79F804AB3C5973,
        GROUP_NAME,
        "count_rust_tab_js_w_7d79f804ab3c5973"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d79f804ab3c5973)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d79f804ab3c5973)]
    fn reference_7d79f804ab3c5973(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d79f804ab3c5973"
        );
        std::hint::black_box(result)
    }
    fn setup_native_910420051c326726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_910420051C326726,
        GROUP_NAME,
        "count_javascript_repo_root_s_910420051c326726"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_910420051c326726)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_910420051c326726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_910420051c326726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_910420051c326726)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_910420051c326726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_910420051c326726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_910420051c326726)]
    #[bench::zero_run(args = (7usize), setup = setup_native_910420051c326726)]
    #[bench::space_run(args = (8usize), setup = setup_native_910420051c326726)]
    #[bench::newline_run(args = (9usize), setup = setup_native_910420051c326726)]
    #[bench::alternating(args = (10usize), setup = setup_native_910420051c326726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_910420051c326726)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_910420051c326726)]
    fn native_910420051c326726(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_910420051c326726"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_910420051c326726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_910420051C326726,
        GROUP_NAME,
        "count_rust_repo_root_s_910420051c326726"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_910420051c326726)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_910420051c326726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_910420051c326726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_910420051c326726)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_910420051c326726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_910420051c326726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_910420051c326726)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_910420051c326726)]
    #[bench::space_run(args = (8usize), setup = setup_rust_910420051c326726)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_910420051c326726)]
    #[bench::alternating(args = (10usize), setup = setup_rust_910420051c326726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_910420051c326726)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_910420051c326726)]
    fn rust_910420051c326726(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_910420051c326726"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_910420051c326726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_910420051C326726,
        GROUP_NAME,
        "count_rust_repo_root_s_910420051c326726"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_910420051c326726)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_910420051c326726)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_910420051c326726)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_910420051c326726)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_910420051c326726)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_910420051c326726)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_910420051c326726)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_910420051c326726)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_910420051c326726)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_910420051c326726)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_910420051c326726)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_910420051c326726)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_910420051c326726)]
    fn reference_910420051c326726(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_910420051c326726"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9942ca051b84c257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9942CA051B84C257,
        GROUP_NAME,
        "count_javascript_readonly_s_9942ca051b84c257"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9942ca051b84c257)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9942ca051b84c257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9942ca051b84c257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9942ca051b84c257)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9942ca051b84c257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9942ca051b84c257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9942ca051b84c257)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9942ca051b84c257)]
    #[bench::space_run(args = (8usize), setup = setup_native_9942ca051b84c257)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9942ca051b84c257)]
    #[bench::alternating(args = (10usize), setup = setup_native_9942ca051b84c257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9942ca051b84c257)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9942ca051b84c257)]
    fn native_9942ca051b84c257(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9942ca051b84c257"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9942ca051b84c257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9942CA051B84C257,
        GROUP_NAME,
        "count_rust_readonly_s_9942ca051b84c257"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9942ca051b84c257)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9942ca051b84c257)]
    fn rust_9942ca051b84c257(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9942ca051b84c257"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9942ca051b84c257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9942CA051B84C257,
        GROUP_NAME,
        "count_rust_readonly_s_9942ca051b84c257"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9942ca051b84c257)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9942ca051b84c257)]
    fn reference_9942ca051b84c257(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9942ca051b84c257"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c38ea6883b876c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C38EA6883B876C7B,
        GROUP_NAME,
        "count_javascript_w_c38ea6883b876c7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c38ea6883b876c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c38ea6883b876c7b)]
    fn native_c38ea6883b876c7b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c38ea6883b876c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c38ea6883b876c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C38EA6883B876C7B, GROUP_NAME, "count_rust_w_c38ea6883b876c7b")]
    #[bench::empty(args = (0usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c38ea6883b876c7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c38ea6883b876c7b)]
    fn rust_c38ea6883b876c7b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c38ea6883b876c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c38ea6883b876c7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C38EA6883B876C7B,
        GROUP_NAME,
        "count_rust_w_c38ea6883b876c7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c38ea6883b876c7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c38ea6883b876c7b)]
    fn reference_c38ea6883b876c7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c38ea6883b876c7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_daddf7f7b0d0c64a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DADDF7F7B0D0C64A,
        GROUP_NAME,
        "count_javascript_d_daddf7f7b0d0c64a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::space_run(args = (8usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::alternating(args = (10usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_daddf7f7b0d0c64a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_daddf7f7b0d0c64a)]
    fn native_daddf7f7b0d0c64a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_daddf7f7b0d0c64a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_daddf7f7b0d0c64a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DADDF7F7B0D0C64A, GROUP_NAME, "count_rust_d_daddf7f7b0d0c64a")]
    #[bench::empty(args = (0usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_daddf7f7b0d0c64a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_daddf7f7b0d0c64a)]
    fn rust_daddf7f7b0d0c64a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_daddf7f7b0d0c64a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_daddf7f7b0d0c64a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DADDF7F7B0D0C64A,
        GROUP_NAME,
        "count_rust_d_daddf7f7b0d0c64a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_daddf7f7b0d0c64a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_daddf7f7b0d0c64a)]
    fn reference_daddf7f7b0d0c64a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_daddf7f7b0d0c64a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db9e1b4ee74c4faa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB9E1B4EE74C4FAA,
        GROUP_NAME,
        "count_javascript_d_db9e1b4ee74c4faa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::space_run(args = (8usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::alternating(args = (10usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db9e1b4ee74c4faa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db9e1b4ee74c4faa)]
    fn native_db9e1b4ee74c4faa(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db9e1b4ee74c4faa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db9e1b4ee74c4faa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DB9E1B4EE74C4FAA, GROUP_NAME, "count_rust_d_db9e1b4ee74c4faa")]
    #[bench::empty(args = (0usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db9e1b4ee74c4faa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db9e1b4ee74c4faa)]
    fn rust_db9e1b4ee74c4faa(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db9e1b4ee74c4faa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db9e1b4ee74c4faa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB9E1B4EE74C4FAA,
        GROUP_NAME,
        "count_rust_d_db9e1b4ee74c4faa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db9e1b4ee74c4faa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db9e1b4ee74c4faa)]
    fn reference_db9e1b4ee74c4faa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db9e1b4ee74c4faa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3161d47debeb304c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3161D47DEBEB304C,
        GROUP_NAME,
        "count_javascript_from_s_lib_3161d47debeb304c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3161d47debeb304c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3161d47debeb304c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3161d47debeb304c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3161d47debeb304c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3161d47debeb304c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3161d47debeb304c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3161d47debeb304c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3161d47debeb304c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3161d47debeb304c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3161d47debeb304c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3161d47debeb304c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3161d47debeb304c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3161d47debeb304c)]
    fn native_3161d47debeb304c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3161d47debeb304c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3161d47debeb304c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3161D47DEBEB304C,
        GROUP_NAME,
        "count_rust_from_s_lib_3161d47debeb304c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3161d47debeb304c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3161d47debeb304c)]
    fn rust_3161d47debeb304c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3161d47debeb304c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3161d47debeb304c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3161D47DEBEB304C,
        GROUP_NAME,
        "count_rust_from_s_lib_3161d47debeb304c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3161d47debeb304c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3161d47debeb304c)]
    fn reference_3161d47debeb304c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3161d47debeb304c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5767afd31eefdba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5767AFD31EEFDBA4,
        GROUP_NAME,
        "count_javascript_from_s_app_5767afd31eefdba4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::space_run(args = (8usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::alternating(args = (10usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5767afd31eefdba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5767afd31eefdba4)]
    fn native_5767afd31eefdba4(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5767afd31eefdba4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5767afd31eefdba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5767AFD31EEFDBA4,
        GROUP_NAME,
        "count_rust_from_s_app_5767afd31eefdba4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5767afd31eefdba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5767afd31eefdba4)]
    fn rust_5767afd31eefdba4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5767afd31eefdba4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5767afd31eefdba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5767AFD31EEFDBA4,
        GROUP_NAME,
        "count_rust_from_s_app_5767afd31eefdba4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5767afd31eefdba4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5767afd31eefdba4)]
    fn reference_5767afd31eefdba4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5767afd31eefdba4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c13dd4f60a269957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C13DD4F60A269957,
        GROUP_NAME,
        "count_javascript_s_s_c13dd4f60a269957"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::space_run(args = (8usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::alternating(args = (10usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c13dd4f60a269957)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c13dd4f60a269957)]
    fn native_c13dd4f60a269957(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c13dd4f60a269957"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c13dd4f60a269957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C13DD4F60A269957, GROUP_NAME, "count_rust_s_s_c13dd4f60a269957")]
    #[bench::empty(args = (0usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c13dd4f60a269957)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c13dd4f60a269957)]
    fn rust_c13dd4f60a269957(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c13dd4f60a269957"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c13dd4f60a269957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C13DD4F60A269957,
        GROUP_NAME,
        "count_rust_s_s_c13dd4f60a269957"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c13dd4f60a269957)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c13dd4f60a269957)]
    fn reference_c13dd4f60a269957(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c13dd4f60a269957"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e65ff159358d7be4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E65FF159358D7BE4,
        GROUP_NAME,
        "count_javascript_npm_cli_compare_v_e65ff159358d7be4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e65ff159358d7be4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e65ff159358d7be4)]
    fn native_e65ff159358d7be4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e65ff159358d7be4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e65ff159358d7be4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E65FF159358D7BE4,
        GROUP_NAME,
        "count_rust_npm_cli_compare_v_e65ff159358d7be4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e65ff159358d7be4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e65ff159358d7be4)]
    fn rust_e65ff159358d7be4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e65ff159358d7be4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e65ff159358d7be4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E65FF159358D7BE4,
        GROUP_NAME,
        "count_rust_npm_cli_compare_v_e65ff159358d7be4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e65ff159358d7be4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e65ff159358d7be4)]
    fn reference_e65ff159358d7be4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e65ff159358d7be4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08c3302bc10a0215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08C3302BC10A0215,
        GROUP_NAME,
        "count_javascript_render_s_children_08c3302bc10a0215"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::space_run(args = (8usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::alternating(args = (10usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08c3302bc10a0215)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08c3302bc10a0215)]
    fn native_08c3302bc10a0215(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08c3302bc10a0215"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08c3302bc10a0215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08C3302BC10A0215,
        GROUP_NAME,
        "count_rust_render_s_children_08c3302bc10a0215"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08c3302bc10a0215)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08c3302bc10a0215)]
    fn rust_08c3302bc10a0215(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08c3302bc10a0215"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08c3302bc10a0215(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08C3302BC10A0215,
        GROUP_NAME,
        "count_rust_render_s_children_08c3302bc10a0215"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08c3302bc10a0215)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08c3302bc10a0215)]
    fn reference_08c3302bc10a0215(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08c3302bc10a0215"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bd39238d428f5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0BD39238D428F5D3, GROUP_NAME, "count_rust_layer_0bd39238d428f5d3")]
    #[bench::empty(args = (0usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bd39238d428f5d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bd39238d428f5d3)]
    fn rust_0bd39238d428f5d3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bd39238d428f5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bd39238d428f5d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BD39238D428F5D3,
        GROUP_NAME,
        "count_rust_layer_0bd39238d428f5d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bd39238d428f5d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bd39238d428f5d3)]
    fn reference_0bd39238d428f5d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bd39238d428f5d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_642074901944d1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_642074901944D1B1,
        GROUP_NAME,
        "count_javascript_pattern_642074901944d1b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_642074901944d1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_642074901944d1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_642074901944d1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_642074901944d1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_642074901944d1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_642074901944d1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_642074901944d1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_642074901944d1b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_642074901944d1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_642074901944d1b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_642074901944d1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_642074901944d1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_642074901944d1b1)]
    fn native_642074901944d1b1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_642074901944d1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_642074901944d1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_642074901944D1B1,
        GROUP_NAME,
        "count_rust_pattern_642074901944d1b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_642074901944d1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_642074901944d1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_642074901944d1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_642074901944d1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_642074901944d1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_642074901944d1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_642074901944d1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_642074901944d1b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_642074901944d1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_642074901944d1b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_642074901944d1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_642074901944d1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_642074901944d1b1)]
    fn rust_642074901944d1b1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_642074901944d1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_642074901944d1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_642074901944D1B1,
        GROUP_NAME,
        "count_rust_pattern_642074901944d1b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_642074901944d1b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_642074901944d1b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_642074901944d1b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_642074901944d1b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_642074901944d1b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_642074901944d1b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_642074901944d1b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_642074901944d1b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_642074901944d1b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_642074901944d1b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_642074901944d1b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_642074901944d1b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_642074901944d1b1)]
    fn reference_642074901944d1b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_642074901944d1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bf43404fce04e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BF43404FCE04E2B,
        GROUP_NAME,
        "count_javascript_s_6bf43404fce04e2b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bf43404fce04e2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bf43404fce04e2b)]
    fn native_6bf43404fce04e2b(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bf43404fce04e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bf43404fce04e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6BF43404FCE04E2B, GROUP_NAME, "count_rust_s_6bf43404fce04e2b")]
    #[bench::empty(args = (0usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bf43404fce04e2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bf43404fce04e2b)]
    fn rust_6bf43404fce04e2b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bf43404fce04e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bf43404fce04e2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BF43404FCE04E2B,
        GROUP_NAME,
        "count_rust_s_6bf43404fce04e2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bf43404fce04e2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bf43404fce04e2b)]
    fn reference_6bf43404fce04e2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bf43404fce04e2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7116e85eff366627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7116E85EFF366627,
        GROUP_NAME,
        "count_rust_pattern_7116e85eff366627"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7116e85eff366627)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7116e85eff366627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7116e85eff366627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7116e85eff366627)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7116e85eff366627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7116e85eff366627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7116e85eff366627)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7116e85eff366627)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7116e85eff366627)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7116e85eff366627)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7116e85eff366627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7116e85eff366627)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7116e85eff366627)]
    fn rust_7116e85eff366627(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7116e85eff366627"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7116e85eff366627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7116E85EFF366627,
        GROUP_NAME,
        "count_rust_pattern_7116e85eff366627"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7116e85eff366627)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7116e85eff366627)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7116e85eff366627)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7116e85eff366627)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7116e85eff366627)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7116e85eff366627)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7116e85eff366627)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7116e85eff366627)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7116e85eff366627)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7116e85eff366627)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7116e85eff366627)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7116e85eff366627)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7116e85eff366627)]
    fn reference_7116e85eff366627(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7116e85eff366627"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_906fb9e4b467650d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_906FB9E4B467650D,
        GROUP_NAME,
        "count_rust_pattern_906fb9e4b467650d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_906fb9e4b467650d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_906fb9e4b467650d)]
    fn rust_906fb9e4b467650d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_906fb9e4b467650d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_906fb9e4b467650d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_906FB9E4B467650D,
        GROUP_NAME,
        "count_rust_pattern_906fb9e4b467650d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_906fb9e4b467650d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_906fb9e4b467650d)]
    fn reference_906fb9e4b467650d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_906fb9e4b467650d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a86f8ed218139020(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A86F8ED218139020,
        GROUP_NAME,
        "count_javascript_vite_d_a86f8ed218139020"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a86f8ed218139020)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a86f8ed218139020)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a86f8ed218139020)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a86f8ed218139020)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a86f8ed218139020)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a86f8ed218139020)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a86f8ed218139020)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a86f8ed218139020)]
    #[bench::space_run(args = (8usize), setup = setup_native_a86f8ed218139020)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a86f8ed218139020)]
    #[bench::alternating(args = (10usize), setup = setup_native_a86f8ed218139020)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a86f8ed218139020)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a86f8ed218139020)]
    fn native_a86f8ed218139020(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a86f8ed218139020"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a86f8ed218139020(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A86F8ED218139020,
        GROUP_NAME,
        "count_rust_vite_d_a86f8ed218139020"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a86f8ed218139020)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a86f8ed218139020)]
    fn rust_a86f8ed218139020(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a86f8ed218139020"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a86f8ed218139020(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A86F8ED218139020,
        GROUP_NAME,
        "count_rust_vite_d_a86f8ed218139020"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a86f8ed218139020)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a86f8ed218139020)]
    fn reference_a86f8ed218139020(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a86f8ed218139020"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc11acfe1ee918e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC11ACFE1EE918E1,
        GROUP_NAME,
        "count_javascript_s_bc11acfe1ee918e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc11acfe1ee918e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc11acfe1ee918e1)]
    fn native_bc11acfe1ee918e1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc11acfe1ee918e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc11acfe1ee918e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC11ACFE1EE918E1, GROUP_NAME, "count_rust_s_bc11acfe1ee918e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc11acfe1ee918e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc11acfe1ee918e1)]
    fn rust_bc11acfe1ee918e1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc11acfe1ee918e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc11acfe1ee918e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC11ACFE1EE918E1,
        GROUP_NAME,
        "count_rust_s_bc11acfe1ee918e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc11acfe1ee918e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc11acfe1ee918e1)]
    fn reference_bc11acfe1ee918e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc11acfe1ee918e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2c3cc9e85ed99fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2C3CC9E85ED99FA,
        GROUP_NAME,
        "count_javascript_render_s_children_d2c3cc9e85ed99fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2c3cc9e85ed99fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2c3cc9e85ed99fa)]
    fn native_d2c3cc9e85ed99fa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2c3cc9e85ed99fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2c3cc9e85ed99fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2C3CC9E85ED99FA,
        GROUP_NAME,
        "count_rust_render_s_children_d2c3cc9e85ed99fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2c3cc9e85ed99fa)]
    fn rust_d2c3cc9e85ed99fa(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2c3cc9e85ed99fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c3cc9e85ed99fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C3CC9E85ED99FA,
        GROUP_NAME,
        "count_rust_render_s_children_d2c3cc9e85ed99fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c3cc9e85ed99fa)]
    fn reference_d2c3cc9e85ed99fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c3cc9e85ed99fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d53e169e8bb0fc75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D53E169E8BB0FC75,
        GROUP_NAME,
        "count_rust_pattern_d53e169e8bb0fc75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d53e169e8bb0fc75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d53e169e8bb0fc75)]
    fn rust_d53e169e8bb0fc75(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d53e169e8bb0fc75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d53e169e8bb0fc75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D53E169E8BB0FC75,
        GROUP_NAME,
        "count_rust_pattern_d53e169e8bb0fc75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d53e169e8bb0fc75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d53e169e8bb0fc75)]
    fn reference_d53e169e8bb0fc75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d53e169e8bb0fc75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f60a35d60c56b016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F60A35D60C56B016,
        GROUP_NAME,
        "count_rust_template_f60a35d60c56b016"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f60a35d60c56b016)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f60a35d60c56b016)]
    fn rust_f60a35d60c56b016(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f60a35d60c56b016"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f60a35d60c56b016(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F60A35D60C56B016,
        GROUP_NAME,
        "count_rust_template_f60a35d60c56b016"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f60a35d60c56b016)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f60a35d60c56b016)]
    fn reference_f60a35d60c56b016(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f60a35d60c56b016"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f014cebdfabac40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F014CEBDFABAC40,
        GROUP_NAME,
        "count_javascript_pattern_2f014cebdfabac40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f014cebdfabac40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f014cebdfabac40)]
    fn native_2f014cebdfabac40(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f014cebdfabac40"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f014cebdfabac40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F014CEBDFABAC40,
        GROUP_NAME,
        "count_rust_pattern_2f014cebdfabac40"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f014cebdfabac40)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f014cebdfabac40)]
    fn rust_2f014cebdfabac40(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f014cebdfabac40"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f014cebdfabac40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F014CEBDFABAC40,
        GROUP_NAME,
        "count_rust_pattern_2f014cebdfabac40"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f014cebdfabac40)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f014cebdfabac40)]
    fn reference_2f014cebdfabac40(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f014cebdfabac40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5d8f1c7af0c3c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5D8F1C7AF0C3C4C,
        GROUP_NAME,
        "count_javascript_new_w_w_options_d5d8f1c7af0c3c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5d8f1c7af0c3c4c)]
    fn native_d5d8f1c7af0c3c4c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5d8f1c7af0c3c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5d8f1c7af0c3c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5D8F1C7AF0C3C4C,
        GROUP_NAME,
        "count_rust_new_w_w_options_d5d8f1c7af0c3c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5d8f1c7af0c3c4c)]
    fn rust_d5d8f1c7af0c3c4c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5d8f1c7af0c3c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5d8f1c7af0c3c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5D8F1C7AF0C3C4C,
        GROUP_NAME,
        "count_rust_new_w_w_options_d5d8f1c7af0c3c4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5d8f1c7af0c3c4c)]
    fn reference_d5d8f1c7af0c3c4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5d8f1c7af0c3c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6286c3a39162b658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6286C3A39162B658,
        GROUP_NAME,
        "count_javascript_export_s_const_s_6286c3a39162b658"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6286c3a39162b658)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6286c3a39162b658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6286c3a39162b658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6286c3a39162b658)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6286c3a39162b658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6286c3a39162b658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6286c3a39162b658)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6286c3a39162b658)]
    #[bench::space_run(args = (8usize), setup = setup_native_6286c3a39162b658)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6286c3a39162b658)]
    #[bench::alternating(args = (10usize), setup = setup_native_6286c3a39162b658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6286c3a39162b658)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6286c3a39162b658)]
    fn native_6286c3a39162b658(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6286c3a39162b658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6286c3a39162b658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6286C3A39162B658,
        GROUP_NAME,
        "count_rust_export_s_const_s_6286c3a39162b658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6286c3a39162b658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6286c3a39162b658)]
    fn rust_6286c3a39162b658(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6286c3a39162b658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6286c3a39162b658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6286C3A39162B658,
        GROUP_NAME,
        "count_rust_export_s_const_s_6286c3a39162b658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6286c3a39162b658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6286c3a39162b658)]
    fn reference_6286c3a39162b658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6286c3a39162b658"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d5389ef3dafc3e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D5389EF3DAFC3E6,
        GROUP_NAME,
        "count_javascript_export_s_const_s_2d5389ef3dafc3e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d5389ef3dafc3e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d5389ef3dafc3e6)]
    fn native_2d5389ef3dafc3e6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d5389ef3dafc3e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d5389ef3dafc3e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D5389EF3DAFC3E6,
        GROUP_NAME,
        "count_rust_export_s_const_s_2d5389ef3dafc3e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d5389ef3dafc3e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d5389ef3dafc3e6)]
    fn rust_2d5389ef3dafc3e6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d5389ef3dafc3e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d5389ef3dafc3e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D5389EF3DAFC3E6,
        GROUP_NAME,
        "count_rust_export_s_const_s_2d5389ef3dafc3e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d5389ef3dafc3e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d5389ef3dafc3e6)]
    fn reference_2d5389ef3dafc3e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d5389ef3dafc3e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbda78a447d2f631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBDA78A447D2F631,
        GROUP_NAME,
        "count_javascript_pattern_dbda78a447d2f631"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbda78a447d2f631)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbda78a447d2f631)]
    fn native_dbda78a447d2f631(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbda78a447d2f631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbda78a447d2f631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBDA78A447D2F631,
        GROUP_NAME,
        "count_rust_pattern_dbda78a447d2f631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbda78a447d2f631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbda78a447d2f631)]
    fn rust_dbda78a447d2f631(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbda78a447d2f631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbda78a447d2f631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBDA78A447D2F631,
        GROUP_NAME,
        "count_rust_pattern_dbda78a447d2f631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbda78a447d2f631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbda78a447d2f631)]
    fn reference_dbda78a447d2f631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbda78a447d2f631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_222ed62f629c7387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_222ED62F629C7387,
        GROUP_NAME,
        "count_rust_pattern_222ed62f629c7387"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::space_run(args = (8usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::alternating(args = (10usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_222ed62f629c7387)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_222ed62f629c7387)]
    fn rust_222ed62f629c7387(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_222ed62f629c7387"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_222ed62f629c7387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_222ED62F629C7387,
        GROUP_NAME,
        "count_rust_pattern_222ed62f629c7387"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_222ed62f629c7387)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_222ed62f629c7387)]
    fn reference_222ed62f629c7387(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_222ed62f629c7387"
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
                criterion::BenchmarkId::new(NATIVE_0C61169531B7DB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c61169531b7db9b(regime);
                    bencher.iter(|| native_0c61169531b7db9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C61169531B7DB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c61169531b7db9b(regime);
                    bencher.iter(|| rust_0c61169531b7db9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C61169531B7DB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c61169531b7db9b(regime);
                    bencher.iter(|| reference_0c61169531b7db9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D737F775B978AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d737f775b978ac7(regime);
                    bencher.iter(|| rust_3d737f775b978ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D737F775B978AC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d737f775b978ac7(regime);
                    bencher.iter(|| reference_3d737f775b978ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44AB2C9C74D8D7FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44ab2c9c74d8d7fc(regime);
                    bencher.iter(|| native_44ab2c9c74d8d7fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44AB2C9C74D8D7FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44ab2c9c74d8d7fc(regime);
                    bencher.iter(|| rust_44ab2c9c74d8d7fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44AB2C9C74D8D7FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44ab2c9c74d8d7fc(regime);
                    bencher.iter(|| reference_44ab2c9c74d8d7fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4DEB7751EB03BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4deb7751eb03bd(regime);
                    bencher.iter(|| rust_4e4deb7751eb03bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4DEB7751EB03BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4deb7751eb03bd(regime);
                    bencher.iter(|| reference_4e4deb7751eb03bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C2C3719E167E154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c2c3719e167e154(regime);
                    bencher.iter(|| native_6c2c3719e167e154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C2C3719E167E154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c2c3719e167e154(regime);
                    bencher.iter(|| rust_6c2c3719e167e154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C2C3719E167E154.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c2c3719e167e154(regime);
                    bencher.iter(|| reference_6c2c3719e167e154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D79F804AB3C5973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d79f804ab3c5973(regime);
                    bencher.iter(|| native_7d79f804ab3c5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D79F804AB3C5973.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d79f804ab3c5973(regime);
                    bencher.iter(|| rust_7d79f804ab3c5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D79F804AB3C5973.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d79f804ab3c5973(regime);
                    bencher.iter(|| reference_7d79f804ab3c5973(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_910420051C326726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_910420051c326726(regime);
                    bencher.iter(|| native_910420051c326726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_910420051C326726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_910420051c326726(regime);
                    bencher.iter(|| rust_910420051c326726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_910420051C326726.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_910420051c326726(regime);
                    bencher.iter(|| reference_910420051c326726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9942CA051B84C257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9942ca051b84c257(regime);
                    bencher.iter(|| native_9942ca051b84c257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9942CA051B84C257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9942ca051b84c257(regime);
                    bencher.iter(|| rust_9942ca051b84c257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9942CA051B84C257.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9942ca051b84c257(regime);
                    bencher.iter(|| reference_9942ca051b84c257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C38EA6883B876C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c38ea6883b876c7b(regime);
                    bencher.iter(|| native_c38ea6883b876c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C38EA6883B876C7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c38ea6883b876c7b(regime);
                    bencher.iter(|| rust_c38ea6883b876c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C38EA6883B876C7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c38ea6883b876c7b(regime);
                    bencher.iter(|| reference_c38ea6883b876c7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DADDF7F7B0D0C64A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_daddf7f7b0d0c64a(regime);
                    bencher.iter(|| native_daddf7f7b0d0c64a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DADDF7F7B0D0C64A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_daddf7f7b0d0c64a(regime);
                    bencher.iter(|| rust_daddf7f7b0d0c64a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DADDF7F7B0D0C64A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_daddf7f7b0d0c64a(regime);
                    bencher.iter(|| reference_daddf7f7b0d0c64a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB9E1B4EE74C4FAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db9e1b4ee74c4faa(regime);
                    bencher.iter(|| native_db9e1b4ee74c4faa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB9E1B4EE74C4FAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db9e1b4ee74c4faa(regime);
                    bencher.iter(|| rust_db9e1b4ee74c4faa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB9E1B4EE74C4FAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db9e1b4ee74c4faa(regime);
                    bencher.iter(|| reference_db9e1b4ee74c4faa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3161D47DEBEB304C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3161d47debeb304c(regime);
                    bencher.iter(|| native_3161d47debeb304c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3161D47DEBEB304C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3161d47debeb304c(regime);
                    bencher.iter(|| rust_3161d47debeb304c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3161D47DEBEB304C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3161d47debeb304c(regime);
                    bencher.iter(|| reference_3161d47debeb304c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5767AFD31EEFDBA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5767afd31eefdba4(regime);
                    bencher.iter(|| native_5767afd31eefdba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5767AFD31EEFDBA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5767afd31eefdba4(regime);
                    bencher.iter(|| rust_5767afd31eefdba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5767AFD31EEFDBA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5767afd31eefdba4(regime);
                    bencher.iter(|| reference_5767afd31eefdba4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C13DD4F60A269957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c13dd4f60a269957(regime);
                    bencher.iter(|| native_c13dd4f60a269957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C13DD4F60A269957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c13dd4f60a269957(regime);
                    bencher.iter(|| rust_c13dd4f60a269957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C13DD4F60A269957.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c13dd4f60a269957(regime);
                    bencher.iter(|| reference_c13dd4f60a269957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E65FF159358D7BE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e65ff159358d7be4(regime);
                    bencher.iter(|| native_e65ff159358d7be4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E65FF159358D7BE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e65ff159358d7be4(regime);
                    bencher.iter(|| rust_e65ff159358d7be4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E65FF159358D7BE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e65ff159358d7be4(regime);
                    bencher.iter(|| reference_e65ff159358d7be4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08C3302BC10A0215.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08c3302bc10a0215(regime);
                    bencher.iter(|| native_08c3302bc10a0215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08C3302BC10A0215.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08c3302bc10a0215(regime);
                    bencher.iter(|| rust_08c3302bc10a0215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08C3302BC10A0215.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08c3302bc10a0215(regime);
                    bencher.iter(|| reference_08c3302bc10a0215(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BD39238D428F5D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bd39238d428f5d3(regime);
                    bencher.iter(|| rust_0bd39238d428f5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BD39238D428F5D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bd39238d428f5d3(regime);
                    bencher.iter(|| reference_0bd39238d428f5d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_642074901944D1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_642074901944d1b1(regime);
                    bencher.iter(|| native_642074901944d1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_642074901944D1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_642074901944d1b1(regime);
                    bencher.iter(|| rust_642074901944d1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_642074901944D1B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_642074901944d1b1(regime);
                    bencher.iter(|| reference_642074901944d1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BF43404FCE04E2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bf43404fce04e2b(regime);
                    bencher.iter(|| native_6bf43404fce04e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BF43404FCE04E2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bf43404fce04e2b(regime);
                    bencher.iter(|| rust_6bf43404fce04e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BF43404FCE04E2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bf43404fce04e2b(regime);
                    bencher.iter(|| reference_6bf43404fce04e2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7116E85EFF366627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7116e85eff366627(regime);
                    bencher.iter(|| rust_7116e85eff366627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7116E85EFF366627.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7116e85eff366627(regime);
                    bencher.iter(|| reference_7116e85eff366627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_906FB9E4B467650D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_906fb9e4b467650d(regime);
                    bencher.iter(|| rust_906fb9e4b467650d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_906FB9E4B467650D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_906fb9e4b467650d(regime);
                    bencher.iter(|| reference_906fb9e4b467650d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A86F8ED218139020.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a86f8ed218139020(regime);
                    bencher.iter(|| native_a86f8ed218139020(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A86F8ED218139020.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a86f8ed218139020(regime);
                    bencher.iter(|| rust_a86f8ed218139020(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A86F8ED218139020.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a86f8ed218139020(regime);
                    bencher.iter(|| reference_a86f8ed218139020(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC11ACFE1EE918E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc11acfe1ee918e1(regime);
                    bencher.iter(|| native_bc11acfe1ee918e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC11ACFE1EE918E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc11acfe1ee918e1(regime);
                    bencher.iter(|| rust_bc11acfe1ee918e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC11ACFE1EE918E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc11acfe1ee918e1(regime);
                    bencher.iter(|| reference_bc11acfe1ee918e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2C3CC9E85ED99FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2c3cc9e85ed99fa(regime);
                    bencher.iter(|| native_d2c3cc9e85ed99fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2C3CC9E85ED99FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2c3cc9e85ed99fa(regime);
                    bencher.iter(|| rust_d2c3cc9e85ed99fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C3CC9E85ED99FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c3cc9e85ed99fa(regime);
                    bencher.iter(|| reference_d2c3cc9e85ed99fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D53E169E8BB0FC75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d53e169e8bb0fc75(regime);
                    bencher.iter(|| rust_d53e169e8bb0fc75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D53E169E8BB0FC75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d53e169e8bb0fc75(regime);
                    bencher.iter(|| reference_d53e169e8bb0fc75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F60A35D60C56B016.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f60a35d60c56b016(regime);
                    bencher.iter(|| rust_f60a35d60c56b016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F60A35D60C56B016.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f60a35d60c56b016(regime);
                    bencher.iter(|| reference_f60a35d60c56b016(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F014CEBDFABAC40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f014cebdfabac40(regime);
                    bencher.iter(|| native_2f014cebdfabac40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F014CEBDFABAC40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f014cebdfabac40(regime);
                    bencher.iter(|| rust_2f014cebdfabac40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F014CEBDFABAC40.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f014cebdfabac40(regime);
                    bencher.iter(|| reference_2f014cebdfabac40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5D8F1C7AF0C3C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5d8f1c7af0c3c4c(regime);
                    bencher.iter(|| native_d5d8f1c7af0c3c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5D8F1C7AF0C3C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5d8f1c7af0c3c4c(regime);
                    bencher.iter(|| rust_d5d8f1c7af0c3c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5D8F1C7AF0C3C4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5d8f1c7af0c3c4c(regime);
                    bencher.iter(|| reference_d5d8f1c7af0c3c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6286C3A39162B658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6286c3a39162b658(regime);
                    bencher.iter(|| native_6286c3a39162b658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6286C3A39162B658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6286c3a39162b658(regime);
                    bencher.iter(|| rust_6286c3a39162b658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6286C3A39162B658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6286c3a39162b658(regime);
                    bencher.iter(|| reference_6286c3a39162b658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D5389EF3DAFC3E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d5389ef3dafc3e6(regime);
                    bencher.iter(|| native_2d5389ef3dafc3e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D5389EF3DAFC3E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d5389ef3dafc3e6(regime);
                    bencher.iter(|| rust_2d5389ef3dafc3e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D5389EF3DAFC3E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d5389ef3dafc3e6(regime);
                    bencher.iter(|| reference_2d5389ef3dafc3e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBDA78A447D2F631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbda78a447d2f631(regime);
                    bencher.iter(|| native_dbda78a447d2f631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBDA78A447D2F631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbda78a447d2f631(regime);
                    bencher.iter(|| rust_dbda78a447d2f631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBDA78A447D2F631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbda78a447d2f631(regime);
                    bencher.iter(|| reference_dbda78a447d2f631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_222ED62F629C7387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_222ed62f629c7387(regime);
                    bencher.iter(|| rust_222ed62f629c7387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_222ED62F629C7387.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_222ed62f629c7387(regime);
                    bencher.iter(|| reference_222ed62f629c7387(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0C61169531B7DB9B , RUST_0C61169531B7DB9B , REFERENCE_0C61169531B7DB9B , RUST_3D737F775B978AC7 , REFERENCE_3D737F775B978AC7 , NATIVE_44AB2C9C74D8D7FC , RUST_44AB2C9C74D8D7FC , REFERENCE_44AB2C9C74D8D7FC , RUST_4E4DEB7751EB03BD , REFERENCE_4E4DEB7751EB03BD , NATIVE_6C2C3719E167E154 , RUST_6C2C3719E167E154 , REFERENCE_6C2C3719E167E154 , NATIVE_7D79F804AB3C5973 , RUST_7D79F804AB3C5973 , REFERENCE_7D79F804AB3C5973 , NATIVE_910420051C326726 , RUST_910420051C326726 , REFERENCE_910420051C326726 , NATIVE_9942CA051B84C257 , RUST_9942CA051B84C257 , REFERENCE_9942CA051B84C257 , NATIVE_C38EA6883B876C7B , RUST_C38EA6883B876C7B , REFERENCE_C38EA6883B876C7B , NATIVE_DADDF7F7B0D0C64A , RUST_DADDF7F7B0D0C64A , REFERENCE_DADDF7F7B0D0C64A , NATIVE_DB9E1B4EE74C4FAA , RUST_DB9E1B4EE74C4FAA , REFERENCE_DB9E1B4EE74C4FAA , NATIVE_3161D47DEBEB304C , RUST_3161D47DEBEB304C , REFERENCE_3161D47DEBEB304C , NATIVE_5767AFD31EEFDBA4 , RUST_5767AFD31EEFDBA4 , REFERENCE_5767AFD31EEFDBA4 , NATIVE_C13DD4F60A269957 , RUST_C13DD4F60A269957 , REFERENCE_C13DD4F60A269957 , NATIVE_E65FF159358D7BE4 , RUST_E65FF159358D7BE4 , REFERENCE_E65FF159358D7BE4 , NATIVE_08C3302BC10A0215 , RUST_08C3302BC10A0215 , REFERENCE_08C3302BC10A0215 , RUST_0BD39238D428F5D3 , REFERENCE_0BD39238D428F5D3 , NATIVE_642074901944D1B1 , RUST_642074901944D1B1 , REFERENCE_642074901944D1B1 , NATIVE_6BF43404FCE04E2B , RUST_6BF43404FCE04E2B , REFERENCE_6BF43404FCE04E2B , RUST_7116E85EFF366627 , REFERENCE_7116E85EFF366627 , RUST_906FB9E4B467650D , REFERENCE_906FB9E4B467650D , NATIVE_A86F8ED218139020 , RUST_A86F8ED218139020 , REFERENCE_A86F8ED218139020 , NATIVE_BC11ACFE1EE918E1 , RUST_BC11ACFE1EE918E1 , REFERENCE_BC11ACFE1EE918E1 , NATIVE_D2C3CC9E85ED99FA , RUST_D2C3CC9E85ED99FA , REFERENCE_D2C3CC9E85ED99FA , RUST_D53E169E8BB0FC75 , REFERENCE_D53E169E8BB0FC75 , RUST_F60A35D60C56B016 , REFERENCE_F60A35D60C56B016 , NATIVE_2F014CEBDFABAC40 , RUST_2F014CEBDFABAC40 , REFERENCE_2F014CEBDFABAC40 , NATIVE_D5D8F1C7AF0C3C4C , RUST_D5D8F1C7AF0C3C4C , REFERENCE_D5D8F1C7AF0C3C4C , NATIVE_6286C3A39162B658 , RUST_6286C3A39162B658 , REFERENCE_6286C3A39162B658 , NATIVE_2D5389EF3DAFC3E6 , RUST_2D5389EF3DAFC3E6 , REFERENCE_2D5389EF3DAFC3E6 , NATIVE_DBDA78A447D2F631 , RUST_DBDA78A447D2F631 , REFERENCE_DBDA78A447D2F631 , RUST_222ED62F629C7387 , REFERENCE_222ED62F629C7387] , } , } ,);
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
