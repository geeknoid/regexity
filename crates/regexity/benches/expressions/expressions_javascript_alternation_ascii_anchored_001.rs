//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_001";
regexity::regex!(Native0, "^(none|and|or|not)$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(none|and|or|not)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(Eval|Internal|Range|Reference|Syntax|Type|URI)Error$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(Eval|Internal|Range|Reference|Syntax|Type|URI)Error$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(\\^|~|<=|<|>=|>|=|v|!)", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(\\^|~|<=|<|>=|>|=|v|!)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(area|base|br|col|command|embed|hr|img|input|keygen|link|meta|param|source|track|wbr)$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(area|base|br|col|command|embed|hr|img|input|keygen|link|meta|param|source|track|wbr)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^ *(?:text|application)\\/javascript *$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^ *(?:text|application)\\/javascript *$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(repeating-)?(conic|linear|radial)-gradient\\(",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(repeating-)?(conic|linear|radial)-gradient\\(",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^[+-]?(?:0+\\.?0*|\\.0+)m?s$",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[+-]?(?:0+\\.?0*|\\.0+)m?s$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[fx]?(?:describe|it|test)$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[fx]?(?:describe|it|test)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\^?(zip:|\\/zip(\\/ts-nul-authority)?)\\/+",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^\\^?(zip:|\\/zip(\\/ts-nul-authority)?)\\/+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\^?(zip:|\\/zip\\/)", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\^?(zip:|\\/zip\\/)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^\\.?\\.(\\/|$)", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^\\.?\\.(\\/|$)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^p?npm_(config|package|lifecycle|node|command|execpath)(_|$)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^p?npm_(config|package|lifecycle|node|command|execpath)(_|$)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\n?(?: {4,}|\\t)", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\n?(?: {4,}|\\t)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^-((webkit)|(moz)|(o)|(ms))-",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^-((webkit)|(moz)|(o)|(ms))-", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^https:\\/\\/registry\\.npmjs\\.org($|\\/)",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^https:\\/\\/registry\\.npmjs\\.org($|\\/)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^create(-|$)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^create(-|$)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^https:\\/\\/npm\\.pkg\\.github\\.com(\\/|$)",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^https:\\/\\/npm\\.pkg\\.github\\.com(\\/|$)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^npm(@|$)", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^npm(@|$)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^--(debug|inspect)", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^--(debug|inspect)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^MINGW(32|64)$", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^MINGW(32|64)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^deno-(?<cpu>aarch64|x86_64)-(?<os>apple-darwin|unknown-linux-gnu|pc-windows-msvc)\\.zip\\.sha256sum$",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^deno-(?<cpu>aarch64|x86_64)-(?<os>apple-darwin|unknown-linux-gnu|pc-windows-msvc)\\.zip\\.sha256sum$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^nth-(last-)?(child|of-type)$",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^nth-(last-)?(child|of-type)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^prettier-ignore(?:-(start|end))?$",
    dialect = JavaScript
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^prettier-ignore(?:-(start|end))?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\.\\.?(?:[/\\\\]|$)", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\.\\.?(?:[/\\\\]|$)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\.\\.?(?:\\/|$)", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\.\\.?(?:\\/|$)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^on:?(?:Once|Passive|Capture)$",
    dialect = JavaScript
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^on:?(?:Once|Passive|Capture)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\.\\.(?:[\\\\/]|$)", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\.\\.(?:[\\\\/]|$)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^m(?:[ions]|text)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^m(?:[ions]|text)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^bun(?::|$)", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^bun(?::|$)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^definePropert(?:y|ies)$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^definePropert(?:y|ies)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^For(?:In|Of)Statement", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^For(?:In|Of)Statement", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^data:(?:text|application)\\/typescript",
    dialect = JavaScript
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^data:(?:text|application)\\/typescript",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10233usize,
        id: "30a1616cdce6db11",
        pattern: "^(none|and|or|not)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/CssParser.js",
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
        index: 9548usize,
        id: "721aa43e077bce8a",
        pattern: "^(Eval|Internal|Range|Reference|Syntax|Type|URI)Error$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/deferred/exceptionHook.js",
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
        index: 9944usize,
        id: "621120c72eb5f7ea",
        pattern: "^(\\^|~|<=|<|>=|>|=|v|!)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/util/semver.js",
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
        index: 10103usize,
        id: "47aabe047766d577",
        pattern: "^(area|base|br|col|command|embed|hr|img|input|keygen|link|meta|param|source|track|wbr)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/util.ts",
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
        index: 8588usize,
        id: "581c6e446c5bf36c",
        pattern: "^ *(?:text|application)\\/javascript *$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 10247usize,
        id: "963de96edaa440e1",
        pattern: "^(repeating-)?(conic|linear|radial)-gradient\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/infer-data-type.ts",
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
        index: 10962usize,
        id: "9ff4651ab6855fa2",
        pattern: "^[+-]?(?:0+\\.?0*|\\.0+)m?s$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 11674usize,
        id: "e77fc74524dc6d2e",
        pattern: "^[fx]?(?:describe|it|test)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/print/template-literal.js",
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
        index: 11952usize,
        id: "37c17b0e9ff4eff8",
        pattern: "^\\^?(zip:|\\/zip(\\/ts-nul-authority)?)\\/+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 11953usize,
        id: "1e8d3e752ff2758d",
        pattern: "^\\^?(zip:|\\/zip\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/.yarn/sdks/typescript/lib/tsserver.js",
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
        index: 11779usize,
        id: "9432acfc17e5f0d6",
        pattern: "^\\.?\\.(\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/path.ts",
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
        index: 12773usize,
        id: "22404cfe7de6b5f8",
        pattern: "^p?npm_(config|package|lifecycle|node|command|execpath)(_|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/__utils__/jest-config/config.js",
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
        index: 12005usize,
        id: "7831204c9ac97dd0",
        pattern: "^\\n?(?: {4,}|\\t)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/preprocess.js",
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
        index: 10295usize,
        id: "a82ea019f456bda9",
        pattern: "^-((webkit)|(moz)|(o)|(ms))-",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/css.js",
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
        index: 12624usize,
        id: "f83467fe549d3793",
        pattern: "^https:\\/\\/registry\\.npmjs\\.org($|\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm/sources/NpmSemverFetcher.ts",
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
        index: 12429usize,
        id: "43c1fed04c0546a9",
        pattern: "^create(-|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-dlx/sources/commands/create.ts",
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
        index: 12622usize,
        id: "4bda12ca0dc9c065",
        pattern: "^https:\\/\\/npm\\.pkg\\.github\\.com(\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-npm-cli/sources/commands/npm/login.ts",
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
        index: 12742usize,
        id: "ebdc2001a99144a5",
        pattern: "^npm(@|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/cli/update-notifier.js",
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
        index: 10311usize,
        id: "4ca81e90f7b9648f",
        pattern: "^--(debug|inspect)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-worker/src/workers/ChildProcessWorker.ts",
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
        index: 10797usize,
        id: "03ac46d3c1a9de59",
        pattern: "^MINGW(32|64)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/utils/is-windows.js",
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
        index: 12468usize,
        id: "593bb16f03ade3dd",
        pattern: "^deno-(?<cpu>aarch64|x86_64)-(?<os>apple-darwin|unknown-linux-gnu|pc-windows-msvc)\\.zip\\.sha256sum$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/runtime/deno-resolver/src/index.ts",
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
        index: 12746usize,
        id: "b40ee4a46c37ad88",
        pattern: "^nth-(last-)?(child|of-type)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12798usize,
        id: "1f0fb2d906c4d897",
        pattern: "^prettier-ignore(?:-(start|end))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/utilities.js",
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
        index: 11785usize,
        id: "8288353dd7627a53",
        pattern: "^\\.\\.?(?:[/\\\\]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/resolve.ts",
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
        index: 11786usize,
        id: "e9dcdf807a177235",
        pattern: "^\\.\\.?(?:\\/|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/sharing/ProvideSharedPlugin.js",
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
        index: 12750usize,
        id: "02d853b270ac25cf",
        pattern: "^on:?(?:Once|Passive|Capture)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/runtime-dom/src/modules/events.ts",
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
        index: 11784usize,
        id: "d95703d55919eaa6",
        pattern: "^\\.\\.(?:[\\\\/]|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/arborist/load-actual.js",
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
        index: 12706usize,
        id: "817d80f10242620a",
        pattern: "^m(?:[ions]|text)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/compiler-dom/src/parserOptions.ts",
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
        index: 12410usize,
        id: "01efd5e07adb0b42",
        pattern: "^bun(?::|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/bun/BunTargetPlugin.js",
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
        index: 12465usize,
        id: "0f7417e51d733c8e",
        pattern: "^definePropert(?:y|ies)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-extend-native.js",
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
        index: 10717usize,
        id: "ba856da9adc5ea3f",
        pattern: "^For(?:In|Of)Statement",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/semi.js",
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
        index: 12441usize,
        id: "dd0a9c4cf1e70698",
        pattern: "^data:(?:text|application)\\/typescript",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/typescript/TypeScriptPlugin.js",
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
    fn setup_rust_30a1616cdce6db11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30A1616CDCE6DB11,
        GROUP_NAME,
        "count_rust_none_and_or_not_30a1616cdce6db11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30a1616cdce6db11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30a1616cdce6db11)]
    fn rust_30a1616cdce6db11(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30a1616cdce6db11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30a1616cdce6db11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30A1616CDCE6DB11,
        GROUP_NAME,
        "count_rust_none_and_or_not_30a1616cdce6db11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30a1616cdce6db11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30a1616cdce6db11)]
    fn reference_30a1616cdce6db11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30a1616cdce6db11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_721aa43e077bce8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_721AA43E077BCE8A,
        GROUP_NAME,
        "count_rust_eval_internal_range_referenc_721aa43e077bce8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_721aa43e077bce8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_721aa43e077bce8a)]
    fn rust_721aa43e077bce8a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_721aa43e077bce8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_721aa43e077bce8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_721AA43E077BCE8A,
        GROUP_NAME,
        "count_rust_eval_internal_range_referenc_721aa43e077bce8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_721aa43e077bce8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_721aa43e077bce8a)]
    fn reference_721aa43e077bce8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_721aa43e077bce8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_621120c72eb5f7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_621120C72EB5F7EA, GROUP_NAME, "count_rust_v_621120c72eb5f7ea")]
    #[bench::empty(args = (0usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_621120c72eb5f7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_621120c72eb5f7ea)]
    fn rust_621120c72eb5f7ea(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_621120c72eb5f7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_621120c72eb5f7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_621120C72EB5F7EA,
        GROUP_NAME,
        "count_rust_v_621120c72eb5f7ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_621120c72eb5f7ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_621120c72eb5f7ea)]
    fn reference_621120c72eb5f7ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_621120c72eb5f7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47aabe047766d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47AABE047766D577,
        GROUP_NAME,
        "count_rust_area_base_br_col_47aabe047766d577"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47aabe047766d577)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47aabe047766d577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47aabe047766d577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47aabe047766d577)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47aabe047766d577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47aabe047766d577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47aabe047766d577)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47aabe047766d577)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47aabe047766d577)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47aabe047766d577)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47aabe047766d577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47aabe047766d577)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47aabe047766d577)]
    fn rust_47aabe047766d577(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47aabe047766d577"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47aabe047766d577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47AABE047766D577,
        GROUP_NAME,
        "count_rust_area_base_br_col_47aabe047766d577"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47aabe047766d577)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47aabe047766d577)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47aabe047766d577)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47aabe047766d577)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47aabe047766d577)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47aabe047766d577)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47aabe047766d577)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47aabe047766d577)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47aabe047766d577)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47aabe047766d577)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47aabe047766d577)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47aabe047766d577)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47aabe047766d577)]
    fn reference_47aabe047766d577(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47aabe047766d577"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_581c6e446c5bf36c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_581C6E446C5BF36C,
        GROUP_NAME,
        "count_rust_text_application_javascript_581c6e446c5bf36c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_581c6e446c5bf36c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_581c6e446c5bf36c)]
    fn rust_581c6e446c5bf36c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_581c6e446c5bf36c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_581c6e446c5bf36c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_581C6E446C5BF36C,
        GROUP_NAME,
        "count_rust_text_application_javascript_581c6e446c5bf36c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_581c6e446c5bf36c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_581c6e446c5bf36c)]
    fn reference_581c6e446c5bf36c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_581c6e446c5bf36c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_963de96edaa440e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_963DE96EDAA440E1,
        GROUP_NAME,
        "count_rust_repeating_conic_linear_radia_963de96edaa440e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_963de96edaa440e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_963de96edaa440e1)]
    fn rust_963de96edaa440e1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_963de96edaa440e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_963de96edaa440e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_963DE96EDAA440E1,
        GROUP_NAME,
        "count_rust_repeating_conic_linear_radia_963de96edaa440e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_963de96edaa440e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_963de96edaa440e1)]
    fn reference_963de96edaa440e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_963de96edaa440e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ff4651ab6855fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FF4651AB6855FA2,
        GROUP_NAME,
        "count_rust_0_0_0_m_9ff4651ab6855fa2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ff4651ab6855fa2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ff4651ab6855fa2)]
    fn rust_9ff4651ab6855fa2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ff4651ab6855fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ff4651ab6855fa2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FF4651AB6855FA2,
        GROUP_NAME,
        "count_rust_0_0_0_m_9ff4651ab6855fa2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ff4651ab6855fa2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ff4651ab6855fa2)]
    fn reference_9ff4651ab6855fa2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ff4651ab6855fa2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e77fc74524dc6d2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E77FC74524DC6D2E,
        GROUP_NAME,
        "count_rust_fx_describe_it_test_e77fc74524dc6d2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e77fc74524dc6d2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e77fc74524dc6d2e)]
    fn rust_e77fc74524dc6d2e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e77fc74524dc6d2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e77fc74524dc6d2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E77FC74524DC6D2E,
        GROUP_NAME,
        "count_rust_fx_describe_it_test_e77fc74524dc6d2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e77fc74524dc6d2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e77fc74524dc6d2e)]
    fn reference_e77fc74524dc6d2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e77fc74524dc6d2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37c17b0e9ff4eff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37C17B0E9FF4EFF8,
        GROUP_NAME,
        "count_rust_zip_zip_ts_nul_37c17b0e9ff4eff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37c17b0e9ff4eff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37c17b0e9ff4eff8)]
    fn rust_37c17b0e9ff4eff8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37c17b0e9ff4eff8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37c17b0e9ff4eff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37C17B0E9FF4EFF8,
        GROUP_NAME,
        "count_rust_zip_zip_ts_nul_37c17b0e9ff4eff8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37c17b0e9ff4eff8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37c17b0e9ff4eff8)]
    fn reference_37c17b0e9ff4eff8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37c17b0e9ff4eff8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e8d3e752ff2758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E8D3E752FF2758D,
        GROUP_NAME,
        "count_rust_zip_zip_1e8d3e752ff2758d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e8d3e752ff2758d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e8d3e752ff2758d)]
    fn rust_1e8d3e752ff2758d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e8d3e752ff2758d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e8d3e752ff2758d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E8D3E752FF2758D,
        GROUP_NAME,
        "count_rust_zip_zip_1e8d3e752ff2758d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e8d3e752ff2758d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e8d3e752ff2758d)]
    fn reference_1e8d3e752ff2758d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e8d3e752ff2758d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9432acfc17e5f0d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9432ACFC17E5F0D6,
        GROUP_NAME,
        "count_rust_pattern_9432acfc17e5f0d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9432acfc17e5f0d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9432acfc17e5f0d6)]
    fn rust_9432acfc17e5f0d6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9432acfc17e5f0d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9432acfc17e5f0d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9432ACFC17E5F0D6,
        GROUP_NAME,
        "count_rust_pattern_9432acfc17e5f0d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9432acfc17e5f0d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9432acfc17e5f0d6)]
    fn reference_9432acfc17e5f0d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9432acfc17e5f0d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22404cfe7de6b5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22404CFE7DE6B5F8,
        GROUP_NAME,
        "count_rust_p_npm_config_package_22404cfe7de6b5f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22404cfe7de6b5f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22404cfe7de6b5f8)]
    fn rust_22404cfe7de6b5f8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22404cfe7de6b5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22404cfe7de6b5f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22404CFE7DE6B5F8,
        GROUP_NAME,
        "count_rust_p_npm_config_package_22404cfe7de6b5f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22404cfe7de6b5f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22404cfe7de6b5f8)]
    fn reference_22404cfe7de6b5f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22404cfe7de6b5f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7831204c9ac97dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7831204C9AC97DD0, GROUP_NAME, "count_rust_n_4_t_7831204c9ac97dd0")]
    #[bench::empty(args = (0usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7831204c9ac97dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7831204c9ac97dd0)]
    fn rust_7831204c9ac97dd0(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7831204c9ac97dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7831204c9ac97dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7831204C9AC97DD0,
        GROUP_NAME,
        "count_rust_n_4_t_7831204c9ac97dd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7831204c9ac97dd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7831204c9ac97dd0)]
    fn reference_7831204c9ac97dd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7831204c9ac97dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82ea019f456bda9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82EA019F456BDA9,
        GROUP_NAME,
        "count_rust_webkit_moz_o_ms_a82ea019f456bda9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82ea019f456bda9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82ea019f456bda9)]
    fn rust_a82ea019f456bda9(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82ea019f456bda9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82ea019f456bda9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82EA019F456BDA9,
        GROUP_NAME,
        "count_rust_webkit_moz_o_ms_a82ea019f456bda9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82ea019f456bda9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82ea019f456bda9)]
    fn reference_a82ea019f456bda9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82ea019f456bda9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f83467fe549d3793(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F83467FE549D3793,
        GROUP_NAME,
        "count_rust_https_registry_npmjs_org_f83467fe549d3793"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f83467fe549d3793)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f83467fe549d3793)]
    fn rust_f83467fe549d3793(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f83467fe549d3793"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f83467fe549d3793(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F83467FE549D3793,
        GROUP_NAME,
        "count_rust_https_registry_npmjs_org_f83467fe549d3793"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f83467fe549d3793)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f83467fe549d3793)]
    fn reference_f83467fe549d3793(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f83467fe549d3793"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43c1fed04c0546a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43C1FED04C0546A9,
        GROUP_NAME,
        "count_rust_create_43c1fed04c0546a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43c1fed04c0546a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43c1fed04c0546a9)]
    fn rust_43c1fed04c0546a9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43c1fed04c0546a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43c1fed04c0546a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43C1FED04C0546A9,
        GROUP_NAME,
        "count_rust_create_43c1fed04c0546a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43c1fed04c0546a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43c1fed04c0546a9)]
    fn reference_43c1fed04c0546a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43c1fed04c0546a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bda12ca0dc9c065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BDA12CA0DC9C065,
        GROUP_NAME,
        "count_rust_https_npm_pkg_github_4bda12ca0dc9c065"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bda12ca0dc9c065)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bda12ca0dc9c065)]
    fn rust_4bda12ca0dc9c065(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bda12ca0dc9c065"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bda12ca0dc9c065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BDA12CA0DC9C065,
        GROUP_NAME,
        "count_rust_https_npm_pkg_github_4bda12ca0dc9c065"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bda12ca0dc9c065)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bda12ca0dc9c065)]
    fn reference_4bda12ca0dc9c065(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bda12ca0dc9c065"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ebdc2001a99144a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EBDC2001A99144A5, GROUP_NAME, "count_rust_npm_ebdc2001a99144a5")]
    #[bench::empty(args = (0usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ebdc2001a99144a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ebdc2001a99144a5)]
    fn rust_ebdc2001a99144a5(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ebdc2001a99144a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ebdc2001a99144a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EBDC2001A99144A5,
        GROUP_NAME,
        "count_rust_npm_ebdc2001a99144a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ebdc2001a99144a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ebdc2001a99144a5)]
    fn reference_ebdc2001a99144a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ebdc2001a99144a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ca81e90f7b9648f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CA81E90F7B9648F,
        GROUP_NAME,
        "count_rust_debug_inspect_4ca81e90f7b9648f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ca81e90f7b9648f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ca81e90f7b9648f)]
    fn rust_4ca81e90f7b9648f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ca81e90f7b9648f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ca81e90f7b9648f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CA81E90F7B9648F,
        GROUP_NAME,
        "count_rust_debug_inspect_4ca81e90f7b9648f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ca81e90f7b9648f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ca81e90f7b9648f)]
    fn reference_4ca81e90f7b9648f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ca81e90f7b9648f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03ac46d3c1a9de59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03AC46D3C1A9DE59,
        GROUP_NAME,
        "count_rust_mingw_32_64_03ac46d3c1a9de59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03ac46d3c1a9de59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03ac46d3c1a9de59)]
    fn rust_03ac46d3c1a9de59(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03ac46d3c1a9de59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03ac46d3c1a9de59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03AC46D3C1A9DE59,
        GROUP_NAME,
        "count_rust_mingw_32_64_03ac46d3c1a9de59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03ac46d3c1a9de59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03ac46d3c1a9de59)]
    fn reference_03ac46d3c1a9de59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03ac46d3c1a9de59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_593bb16f03ade3dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_593BB16F03ADE3DD,
        GROUP_NAME,
        "count_rust_deno_cpu_aarch64_x86_593bb16f03ade3dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_593bb16f03ade3dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_593bb16f03ade3dd)]
    fn rust_593bb16f03ade3dd(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_593bb16f03ade3dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_593bb16f03ade3dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_593BB16F03ADE3DD,
        GROUP_NAME,
        "count_rust_deno_cpu_aarch64_x86_593bb16f03ade3dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_593bb16f03ade3dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_593bb16f03ade3dd)]
    fn reference_593bb16f03ade3dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_593bb16f03ade3dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b40ee4a46c37ad88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B40EE4A46C37AD88,
        GROUP_NAME,
        "count_rust_nth_last_child_of_b40ee4a46c37ad88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b40ee4a46c37ad88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b40ee4a46c37ad88)]
    fn rust_b40ee4a46c37ad88(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b40ee4a46c37ad88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b40ee4a46c37ad88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B40EE4A46C37AD88,
        GROUP_NAME,
        "count_rust_nth_last_child_of_b40ee4a46c37ad88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b40ee4a46c37ad88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b40ee4a46c37ad88)]
    fn reference_b40ee4a46c37ad88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b40ee4a46c37ad88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f0fb2d906c4d897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F0FB2D906C4D897,
        GROUP_NAME,
        "count_rust_prettier_ignore_start_end_1f0fb2d906c4d897"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f0fb2d906c4d897)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f0fb2d906c4d897)]
    fn rust_1f0fb2d906c4d897(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f0fb2d906c4d897"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f0fb2d906c4d897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F0FB2D906C4D897,
        GROUP_NAME,
        "count_rust_prettier_ignore_start_end_1f0fb2d906c4d897"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f0fb2d906c4d897)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f0fb2d906c4d897)]
    fn reference_1f0fb2d906c4d897(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f0fb2d906c4d897"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8288353dd7627a53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8288353DD7627A53,
        GROUP_NAME,
        "count_rust_pattern_8288353dd7627a53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8288353dd7627a53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8288353dd7627a53)]
    fn rust_8288353dd7627a53(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8288353dd7627a53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8288353dd7627a53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8288353DD7627A53,
        GROUP_NAME,
        "count_rust_pattern_8288353dd7627a53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8288353dd7627a53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8288353dd7627a53)]
    fn reference_8288353dd7627a53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8288353dd7627a53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9dcdf807a177235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9DCDF807A177235,
        GROUP_NAME,
        "count_rust_pattern_e9dcdf807a177235"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9dcdf807a177235)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9dcdf807a177235)]
    fn rust_e9dcdf807a177235(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9dcdf807a177235"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9dcdf807a177235(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9DCDF807A177235,
        GROUP_NAME,
        "count_rust_pattern_e9dcdf807a177235"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9dcdf807a177235)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9dcdf807a177235)]
    fn reference_e9dcdf807a177235(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9dcdf807a177235"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02d853b270ac25cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02D853B270AC25CF,
        GROUP_NAME,
        "count_rust_on_once_passive_capture_02d853b270ac25cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02d853b270ac25cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02d853b270ac25cf)]
    fn rust_02d853b270ac25cf(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02d853b270ac25cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02d853b270ac25cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02D853B270AC25CF,
        GROUP_NAME,
        "count_rust_on_once_passive_capture_02d853b270ac25cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02d853b270ac25cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02d853b270ac25cf)]
    fn reference_02d853b270ac25cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02d853b270ac25cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d95703d55919eaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D95703D55919EAA6,
        GROUP_NAME,
        "count_rust_pattern_d95703d55919eaa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d95703d55919eaa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d95703d55919eaa6)]
    fn rust_d95703d55919eaa6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d95703d55919eaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d95703d55919eaa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D95703D55919EAA6,
        GROUP_NAME,
        "count_rust_pattern_d95703d55919eaa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d95703d55919eaa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d95703d55919eaa6)]
    fn reference_d95703d55919eaa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d95703d55919eaa6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_817d80f10242620a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_817D80F10242620A,
        GROUP_NAME,
        "count_rust_m_ions_text_817d80f10242620a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_817d80f10242620a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_817d80f10242620a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_817d80f10242620a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_817d80f10242620a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_817d80f10242620a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_817d80f10242620a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_817d80f10242620a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_817d80f10242620a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_817d80f10242620a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_817d80f10242620a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_817d80f10242620a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_817d80f10242620a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_817d80f10242620a)]
    fn rust_817d80f10242620a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_817d80f10242620a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_817d80f10242620a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_817D80F10242620A,
        GROUP_NAME,
        "count_rust_m_ions_text_817d80f10242620a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_817d80f10242620a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_817d80f10242620a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_817d80f10242620a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_817d80f10242620a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_817d80f10242620a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_817d80f10242620a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_817d80f10242620a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_817d80f10242620a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_817d80f10242620a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_817d80f10242620a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_817d80f10242620a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_817d80f10242620a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_817d80f10242620a)]
    fn reference_817d80f10242620a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_817d80f10242620a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01efd5e07adb0b42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_01EFD5E07ADB0B42, GROUP_NAME, "count_rust_bun_01efd5e07adb0b42")]
    #[bench::empty(args = (0usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01efd5e07adb0b42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01efd5e07adb0b42)]
    fn rust_01efd5e07adb0b42(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01efd5e07adb0b42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01efd5e07adb0b42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01EFD5E07ADB0B42,
        GROUP_NAME,
        "count_rust_bun_01efd5e07adb0b42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01efd5e07adb0b42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01efd5e07adb0b42)]
    fn reference_01efd5e07adb0b42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01efd5e07adb0b42"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f7417e51d733c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F7417E51D733C8E,
        GROUP_NAME,
        "count_rust_definepropert_y_ies_0f7417e51d733c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f7417e51d733c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f7417e51d733c8e)]
    fn rust_0f7417e51d733c8e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f7417e51d733c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f7417e51d733c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F7417E51D733C8E,
        GROUP_NAME,
        "count_rust_definepropert_y_ies_0f7417e51d733c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f7417e51d733c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f7417e51d733c8e)]
    fn reference_0f7417e51d733c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f7417e51d733c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba856da9adc5ea3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BA856DA9ADC5EA3F,
        GROUP_NAME,
        "count_rust_for_in_of_statement_ba856da9adc5ea3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba856da9adc5ea3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba856da9adc5ea3f)]
    fn rust_ba856da9adc5ea3f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba856da9adc5ea3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba856da9adc5ea3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA856DA9ADC5EA3F,
        GROUP_NAME,
        "count_rust_for_in_of_statement_ba856da9adc5ea3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba856da9adc5ea3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba856da9adc5ea3f)]
    fn reference_ba856da9adc5ea3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba856da9adc5ea3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd0a9c4cf1e70698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD0A9C4CF1E70698,
        GROUP_NAME,
        "count_rust_data_text_application_typesc_dd0a9c4cf1e70698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd0a9c4cf1e70698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd0a9c4cf1e70698)]
    fn rust_dd0a9c4cf1e70698(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd0a9c4cf1e70698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd0a9c4cf1e70698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD0A9C4CF1E70698,
        GROUP_NAME,
        "count_rust_data_text_application_typesc_dd0a9c4cf1e70698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd0a9c4cf1e70698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd0a9c4cf1e70698)]
    fn reference_dd0a9c4cf1e70698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd0a9c4cf1e70698"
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
                criterion::BenchmarkId::new(RUST_30A1616CDCE6DB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30a1616cdce6db11(regime);
                    bencher.iter(|| rust_30a1616cdce6db11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30A1616CDCE6DB11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30a1616cdce6db11(regime);
                    bencher.iter(|| reference_30a1616cdce6db11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_721AA43E077BCE8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_721aa43e077bce8a(regime);
                    bencher.iter(|| rust_721aa43e077bce8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_721AA43E077BCE8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_721aa43e077bce8a(regime);
                    bencher.iter(|| reference_721aa43e077bce8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_621120C72EB5F7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_621120c72eb5f7ea(regime);
                    bencher.iter(|| rust_621120c72eb5f7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_621120C72EB5F7EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_621120c72eb5f7ea(regime);
                    bencher.iter(|| reference_621120c72eb5f7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47AABE047766D577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47aabe047766d577(regime);
                    bencher.iter(|| rust_47aabe047766d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47AABE047766D577.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47aabe047766d577(regime);
                    bencher.iter(|| reference_47aabe047766d577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_581C6E446C5BF36C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_581c6e446c5bf36c(regime);
                    bencher.iter(|| rust_581c6e446c5bf36c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_581C6E446C5BF36C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_581c6e446c5bf36c(regime);
                    bencher.iter(|| reference_581c6e446c5bf36c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_963DE96EDAA440E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_963de96edaa440e1(regime);
                    bencher.iter(|| rust_963de96edaa440e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_963DE96EDAA440E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_963de96edaa440e1(regime);
                    bencher.iter(|| reference_963de96edaa440e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FF4651AB6855FA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ff4651ab6855fa2(regime);
                    bencher.iter(|| rust_9ff4651ab6855fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FF4651AB6855FA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ff4651ab6855fa2(regime);
                    bencher.iter(|| reference_9ff4651ab6855fa2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E77FC74524DC6D2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e77fc74524dc6d2e(regime);
                    bencher.iter(|| rust_e77fc74524dc6d2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E77FC74524DC6D2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e77fc74524dc6d2e(regime);
                    bencher.iter(|| reference_e77fc74524dc6d2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37C17B0E9FF4EFF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37c17b0e9ff4eff8(regime);
                    bencher.iter(|| rust_37c17b0e9ff4eff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37C17B0E9FF4EFF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37c17b0e9ff4eff8(regime);
                    bencher.iter(|| reference_37c17b0e9ff4eff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E8D3E752FF2758D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e8d3e752ff2758d(regime);
                    bencher.iter(|| rust_1e8d3e752ff2758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E8D3E752FF2758D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e8d3e752ff2758d(regime);
                    bencher.iter(|| reference_1e8d3e752ff2758d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9432ACFC17E5F0D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9432acfc17e5f0d6(regime);
                    bencher.iter(|| rust_9432acfc17e5f0d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9432ACFC17E5F0D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9432acfc17e5f0d6(regime);
                    bencher.iter(|| reference_9432acfc17e5f0d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22404CFE7DE6B5F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22404cfe7de6b5f8(regime);
                    bencher.iter(|| rust_22404cfe7de6b5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22404CFE7DE6B5F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22404cfe7de6b5f8(regime);
                    bencher.iter(|| reference_22404cfe7de6b5f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7831204C9AC97DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7831204c9ac97dd0(regime);
                    bencher.iter(|| rust_7831204c9ac97dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7831204C9AC97DD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7831204c9ac97dd0(regime);
                    bencher.iter(|| reference_7831204c9ac97dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82EA019F456BDA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82ea019f456bda9(regime);
                    bencher.iter(|| rust_a82ea019f456bda9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82EA019F456BDA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82ea019f456bda9(regime);
                    bencher.iter(|| reference_a82ea019f456bda9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F83467FE549D3793.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f83467fe549d3793(regime);
                    bencher.iter(|| rust_f83467fe549d3793(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F83467FE549D3793.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f83467fe549d3793(regime);
                    bencher.iter(|| reference_f83467fe549d3793(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43C1FED04C0546A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43c1fed04c0546a9(regime);
                    bencher.iter(|| rust_43c1fed04c0546a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43C1FED04C0546A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43c1fed04c0546a9(regime);
                    bencher.iter(|| reference_43c1fed04c0546a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BDA12CA0DC9C065.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bda12ca0dc9c065(regime);
                    bencher.iter(|| rust_4bda12ca0dc9c065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BDA12CA0DC9C065.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bda12ca0dc9c065(regime);
                    bencher.iter(|| reference_4bda12ca0dc9c065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EBDC2001A99144A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ebdc2001a99144a5(regime);
                    bencher.iter(|| rust_ebdc2001a99144a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EBDC2001A99144A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ebdc2001a99144a5(regime);
                    bencher.iter(|| reference_ebdc2001a99144a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CA81E90F7B9648F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ca81e90f7b9648f(regime);
                    bencher.iter(|| rust_4ca81e90f7b9648f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CA81E90F7B9648F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ca81e90f7b9648f(regime);
                    bencher.iter(|| reference_4ca81e90f7b9648f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03AC46D3C1A9DE59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03ac46d3c1a9de59(regime);
                    bencher.iter(|| rust_03ac46d3c1a9de59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03AC46D3C1A9DE59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03ac46d3c1a9de59(regime);
                    bencher.iter(|| reference_03ac46d3c1a9de59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_593BB16F03ADE3DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_593bb16f03ade3dd(regime);
                    bencher.iter(|| rust_593bb16f03ade3dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_593BB16F03ADE3DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_593bb16f03ade3dd(regime);
                    bencher.iter(|| reference_593bb16f03ade3dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B40EE4A46C37AD88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b40ee4a46c37ad88(regime);
                    bencher.iter(|| rust_b40ee4a46c37ad88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B40EE4A46C37AD88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b40ee4a46c37ad88(regime);
                    bencher.iter(|| reference_b40ee4a46c37ad88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F0FB2D906C4D897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f0fb2d906c4d897(regime);
                    bencher.iter(|| rust_1f0fb2d906c4d897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F0FB2D906C4D897.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f0fb2d906c4d897(regime);
                    bencher.iter(|| reference_1f0fb2d906c4d897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8288353DD7627A53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8288353dd7627a53(regime);
                    bencher.iter(|| rust_8288353dd7627a53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8288353DD7627A53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8288353dd7627a53(regime);
                    bencher.iter(|| reference_8288353dd7627a53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9DCDF807A177235.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9dcdf807a177235(regime);
                    bencher.iter(|| rust_e9dcdf807a177235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9DCDF807A177235.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9dcdf807a177235(regime);
                    bencher.iter(|| reference_e9dcdf807a177235(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02D853B270AC25CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02d853b270ac25cf(regime);
                    bencher.iter(|| rust_02d853b270ac25cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02D853B270AC25CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02d853b270ac25cf(regime);
                    bencher.iter(|| reference_02d853b270ac25cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D95703D55919EAA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d95703d55919eaa6(regime);
                    bencher.iter(|| rust_d95703d55919eaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D95703D55919EAA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d95703d55919eaa6(regime);
                    bencher.iter(|| reference_d95703d55919eaa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_817D80F10242620A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_817d80f10242620a(regime);
                    bencher.iter(|| rust_817d80f10242620a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_817D80F10242620A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_817d80f10242620a(regime);
                    bencher.iter(|| reference_817d80f10242620a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01EFD5E07ADB0B42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01efd5e07adb0b42(regime);
                    bencher.iter(|| rust_01efd5e07adb0b42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01EFD5E07ADB0B42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01efd5e07adb0b42(regime);
                    bencher.iter(|| reference_01efd5e07adb0b42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F7417E51D733C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f7417e51d733c8e(regime);
                    bencher.iter(|| rust_0f7417e51d733c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F7417E51D733C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f7417e51d733c8e(regime);
                    bencher.iter(|| reference_0f7417e51d733c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA856DA9ADC5EA3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba856da9adc5ea3f(regime);
                    bencher.iter(|| rust_ba856da9adc5ea3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA856DA9ADC5EA3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba856da9adc5ea3f(regime);
                    bencher.iter(|| reference_ba856da9adc5ea3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD0A9C4CF1E70698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd0a9c4cf1e70698(regime);
                    bencher.iter(|| rust_dd0a9c4cf1e70698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD0A9C4CF1E70698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd0a9c4cf1e70698(regime);
                    bencher.iter(|| reference_dd0a9c4cf1e70698(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_30A1616CDCE6DB11 , REFERENCE_30A1616CDCE6DB11 , RUST_721AA43E077BCE8A , REFERENCE_721AA43E077BCE8A , RUST_621120C72EB5F7EA , REFERENCE_621120C72EB5F7EA , RUST_47AABE047766D577 , REFERENCE_47AABE047766D577 , RUST_581C6E446C5BF36C , REFERENCE_581C6E446C5BF36C , RUST_963DE96EDAA440E1 , REFERENCE_963DE96EDAA440E1 , RUST_9FF4651AB6855FA2 , REFERENCE_9FF4651AB6855FA2 , RUST_E77FC74524DC6D2E , REFERENCE_E77FC74524DC6D2E , RUST_37C17B0E9FF4EFF8 , REFERENCE_37C17B0E9FF4EFF8 , RUST_1E8D3E752FF2758D , REFERENCE_1E8D3E752FF2758D , RUST_9432ACFC17E5F0D6 , REFERENCE_9432ACFC17E5F0D6 , RUST_22404CFE7DE6B5F8 , REFERENCE_22404CFE7DE6B5F8 , RUST_7831204C9AC97DD0 , REFERENCE_7831204C9AC97DD0 , RUST_A82EA019F456BDA9 , REFERENCE_A82EA019F456BDA9 , RUST_F83467FE549D3793 , REFERENCE_F83467FE549D3793 , RUST_43C1FED04C0546A9 , REFERENCE_43C1FED04C0546A9 , RUST_4BDA12CA0DC9C065 , REFERENCE_4BDA12CA0DC9C065 , RUST_EBDC2001A99144A5 , REFERENCE_EBDC2001A99144A5 , RUST_4CA81E90F7B9648F , REFERENCE_4CA81E90F7B9648F , RUST_03AC46D3C1A9DE59 , REFERENCE_03AC46D3C1A9DE59 , RUST_593BB16F03ADE3DD , REFERENCE_593BB16F03ADE3DD , RUST_B40EE4A46C37AD88 , REFERENCE_B40EE4A46C37AD88 , RUST_1F0FB2D906C4D897 , REFERENCE_1F0FB2D906C4D897 , RUST_8288353DD7627A53 , REFERENCE_8288353DD7627A53 , RUST_E9DCDF807A177235 , REFERENCE_E9DCDF807A177235 , RUST_02D853B270AC25CF , REFERENCE_02D853B270AC25CF , RUST_D95703D55919EAA6 , REFERENCE_D95703D55919EAA6 , RUST_817D80F10242620A , REFERENCE_817D80F10242620A , RUST_01EFD5E07ADB0B42 , REFERENCE_01EFD5E07ADB0B42 , RUST_0F7417E51D733C8E , REFERENCE_0F7417E51D733C8E , RUST_BA856DA9ADC5EA3F , REFERENCE_BA856DA9ADC5EA3F , RUST_DD0A9C4CF1E70698 , REFERENCE_DD0A9C4CF1E70698] , } , } ,);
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
