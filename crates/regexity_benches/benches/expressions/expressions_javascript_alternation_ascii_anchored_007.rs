//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_anchored_007";
regexity::regex!(
    Native0,
    "(?:^|[\\\\/])internal[\\\\/]bundled[\\\\/]libs[\\\\/]",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:^|[\\\\/])internal[\\\\/]bundled[\\\\/]libs[\\\\/]",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?:^|\\/)node_modules\\/", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?:^|\\/)node_modules\\/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:^|\\/)\\.\\.$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:^|\\/)\\.\\.$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:^|-)(?:linear|radial|conic)-gradient$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:^|-)(?:linear|radial|conic)-gradient$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?:[/\\\\]|^)\\.(?:prettier|stylelint|lintstaged)rc$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?:[/\\\\]|^)\\.(?:prettier|stylelint|lintstaged)rc$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?:\\/index\\.html|\\.html)$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?:\\/index\\.html|\\.html)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?:Statement|Declaration)$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?:Statement|Declaration)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:let|const)\\b", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:let|const)\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:Statement|Declaration|Function(?:Expression)?|Program)$",
    dialect = JavaScript
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:Statement|Declaration|Function(?:Expression)?|Program)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(?:\\r\\n|\\r|\\n)$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(?:\\r\\n|\\r|\\n)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(?:var|interface|enum)\\b", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(?:var|interface|enum)\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\/\\/)|([a-z]+:(\\/\\/)?)",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(\\/\\/)|([a-z]+:(\\/\\/)?)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^$|^module$|\\/(?:java|ecma)script",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^$|^module$|\\/(?:java|ecma)script", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[\"']|[\"']$", dialect = JavaScript);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[\"']|[\"']$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^ +| +$", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^ +| +$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^_+|_+$", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^_+|_+$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^:{1,2}|\\(\\)$", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^:{1,2}|\\(\\)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[ \\t]*\\r?\\n[ \\t\\r\\n]*|[ \\t]*\\r?\\n[ \\t\\r\\n]*$",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[ \\t]*\\r?\\n[ \\t\\r\\n]*|[ \\t]*\\r?\\n[ \\t\\r\\n]*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^ *| *$", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^ *| *$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\.|^rollup-plugin-|[/@\\\\]",
    dialect = JavaScript
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^\\.|^rollup-plugin-|[/@\\\\]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\.|[\\\\+|/]\\.", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\.|[\\\\+|/]\\.", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^HTML|Element$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^HTML|Element$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\/|\\/$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\/|\\/$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\n|\\n$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\n|\\n$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^ | $", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^ | $", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^'|'$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^'|'$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\"|\"$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\"|\"$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\(|\\)$", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\(|\\)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^-|-$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^-|-$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\[|\\]$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\[|\\]$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^Program|Function", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^Program|Function", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^eval|inline", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^eval|inline", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1050usize,
        id: "4b4f159410f7c648",
        pattern: "(?:^|[\\\\/])internal[\\\\/]bundled[\\\\/]libs[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/Herebyfile.mjs",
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
        index: 1059usize,
        id: "f2cd3718778c47d7",
        pattern: "(?:^|\\/)node_modules\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/shrinkwrap.js",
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
        index: 1058usize,
        id: "b933587172030040",
        pattern: "(?:^|\\/)\\.\\.$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/dev/eslint-plugin/src/utils.js",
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
        index: 1037usize,
        id: "3d23bc121e80d8e1",
        pattern: "(?:^|-)(?:linear|radial|conic)-gradient$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 932usize,
        id: "cfa227b293d8d46b",
        pattern: "(?:[/\\\\]|^)\\.(?:prettier|stylelint|lintstaged)rc$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-yaml/embed.js",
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
        index: 967usize,
        id: "35ef91d954d16a00",
        pattern: "(?:\\/index\\.html|\\.html)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/core/routing/rewrite.ts",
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
        index: 922usize,
        id: "9974b95c5f454d22",
        pattern: "(?:Statement|Declaration)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-unused-vars.js",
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
        index: 1104usize,
        id: "deb0e5e06e1076cd",
        pattern: "(?:let|const)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/tag.js",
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
        index: 923usize,
        id: "38c92e8037be751d",
        pattern: "(?:Statement|Declaration|Function(?:Expression)?|Program)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/no-param-reassign.js",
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
        index: 1008usize,
        id: "efb5622f7ab52a8f",
        pattern: "(?:\\r\\n|\\r|\\n)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/internal-helpers/src/shiki.ts",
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
        index: 1114usize,
        id: "4a7584937d603012",
        pattern: "(?:var|interface|enum)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/tag.js",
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
        index: 9904usize,
        id: "63abe59ab428467a",
        pattern: "^(\\/\\/)|([a-z]+:(\\/\\/)?)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/ObjectLoader.js",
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
        index: 8702usize,
        id: "4b86e2857d3e9b5f",
        pattern: "^$|^module$|\\/(?:java|ecma)script",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/manipulation/var/rscriptType.js",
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
        index: 10945usize,
        id: "8aaa038b2e804ea3",
        pattern: "^[\"']|[\"']$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/assets/fonts/utils.ts",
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
        index: 8596usize,
        id: "93cc657c431c52ab",
        pattern: "^ +| +$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 12344usize,
        id: "b2a43a08fec6c739",
        pattern: "^_+|_+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/camelcase.js",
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
        index: 10550usize,
        id: "be2886ff88e99123",
        pattern: "^:{1,2}|\\(\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 10923usize,
        id: "1f49afc20161666d",
        pattern: "^[ \\t]*\\r?\\n[ \\t\\r\\n]*|[ \\t]*\\r?\\n[ \\t\\r\\n]*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/ast/nodes/JSXText.ts",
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
        index: 8593usize,
        id: "cc922787a6080f11",
        pattern: "^ *| *$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-parsers/sources/grammars/syml.js",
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
        index: 11806usize,
        id: "fd5dca968ee136a1",
        pattern: "^\\.|^rollup-plugin-|[/@\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/cli/run/commandPlugins.ts",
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
        index: 11805usize,
        id: "bb2e867f805d450b",
        pattern: "^\\.|[\\\\+|/]\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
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
        index: 10728usize,
        id: "076c50f2d83813dc",
        pattern: "^HTML|Element$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/runtime/server/render/dom.ts",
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
        index: 11850usize,
        id: "244f338ba6e5becb",
        pattern: "^\\/|\\/$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/patching/commands/src/patchCommit.ts",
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
        index: 12009usize,
        id: "279e1462657c1dc1",
        pattern: "^\\n|\\n$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/build.ts",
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
        index: 8608usize,
        id: "4426f12bc84ce619",
        pattern: "^ | $",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 8728usize,
        id: "633d3f5576a9e0e9",
        pattern: "^'|'$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/completion.js",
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
        index: 8632usize,
        id: "79884d38777b5079",
        pattern: "^\"|\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/generate.mts",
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
        index: 11739usize,
        id: "8b0d238a3c4cfb88",
        pattern: "^\\(|\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/license-resolver/src/index.ts",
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
        index: 10372usize,
        id: "9e2eab857d9b1721",
        pattern: "^-|-$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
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
        index: 11930usize,
        id: "e796be84e55d4dc5",
        pattern: "^\\[|\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/adapters/http.js",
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
        index: 10831usize,
        id: "4473d20002c35ba5",
        pattern: "^Program|Function",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/ast/nodes/shared/IdentifierBase.ts",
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
        index: 12498usize,
        id: "f6b495f73ce6454c",
        pattern: "^eval|inline",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/performance/EmbeddedSourceMapsPlugin.js",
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
    fn setup_rust_4b4f159410f7c648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B4F159410F7C648,
        GROUP_NAME,
        "count_rust_internal_bundled_libs_4b4f159410f7c648"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b4f159410f7c648)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b4f159410f7c648)]
    fn rust_4b4f159410f7c648(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b4f159410f7c648"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b4f159410f7c648(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B4F159410F7C648,
        GROUP_NAME,
        "count_rust_internal_bundled_libs_4b4f159410f7c648"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b4f159410f7c648)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b4f159410f7c648)]
    fn reference_4b4f159410f7c648(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b4f159410f7c648"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2cd3718778c47d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2CD3718778C47D7,
        GROUP_NAME,
        "count_rust_node_modules_f2cd3718778c47d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2cd3718778c47d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2cd3718778c47d7)]
    fn rust_f2cd3718778c47d7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2cd3718778c47d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2cd3718778c47d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2CD3718778C47D7,
        GROUP_NAME,
        "count_rust_node_modules_f2cd3718778c47d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2cd3718778c47d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2cd3718778c47d7)]
    fn reference_f2cd3718778c47d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2cd3718778c47d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b933587172030040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B933587172030040,
        GROUP_NAME,
        "count_rust_pattern_b933587172030040"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b933587172030040)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b933587172030040)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b933587172030040)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b933587172030040)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b933587172030040)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b933587172030040)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b933587172030040)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b933587172030040)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b933587172030040)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b933587172030040)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b933587172030040)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b933587172030040)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b933587172030040)]
    fn rust_b933587172030040(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b933587172030040"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b933587172030040(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B933587172030040,
        GROUP_NAME,
        "count_rust_pattern_b933587172030040"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b933587172030040)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b933587172030040)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b933587172030040)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b933587172030040)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b933587172030040)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b933587172030040)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b933587172030040)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b933587172030040)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b933587172030040)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b933587172030040)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b933587172030040)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b933587172030040)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b933587172030040)]
    fn reference_b933587172030040(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b933587172030040"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d23bc121e80d8e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D23BC121E80D8E1,
        GROUP_NAME,
        "count_rust_linear_radial_conic_gradient_3d23bc121e80d8e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d23bc121e80d8e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d23bc121e80d8e1)]
    fn rust_3d23bc121e80d8e1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d23bc121e80d8e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d23bc121e80d8e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D23BC121E80D8E1,
        GROUP_NAME,
        "count_rust_linear_radial_conic_gradient_3d23bc121e80d8e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d23bc121e80d8e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d23bc121e80d8e1)]
    fn reference_3d23bc121e80d8e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d23bc121e80d8e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfa227b293d8d46b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFA227B293D8D46B,
        GROUP_NAME,
        "count_rust_prettier_stylelint_lintstage_cfa227b293d8d46b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfa227b293d8d46b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfa227b293d8d46b)]
    fn rust_cfa227b293d8d46b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfa227b293d8d46b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfa227b293d8d46b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFA227B293D8D46B,
        GROUP_NAME,
        "count_rust_prettier_stylelint_lintstage_cfa227b293d8d46b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfa227b293d8d46b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfa227b293d8d46b)]
    fn reference_cfa227b293d8d46b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfa227b293d8d46b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35ef91d954d16a00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35EF91D954D16A00,
        GROUP_NAME,
        "count_rust_index_html_html_35ef91d954d16a00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35ef91d954d16a00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35ef91d954d16a00)]
    fn rust_35ef91d954d16a00(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35ef91d954d16a00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35ef91d954d16a00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35EF91D954D16A00,
        GROUP_NAME,
        "count_rust_index_html_html_35ef91d954d16a00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35ef91d954d16a00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35ef91d954d16a00)]
    fn reference_35ef91d954d16a00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35ef91d954d16a00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9974b95c5f454d22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9974B95C5F454D22,
        GROUP_NAME,
        "count_rust_statement_declaration_9974b95c5f454d22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9974b95c5f454d22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9974b95c5f454d22)]
    fn rust_9974b95c5f454d22(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9974b95c5f454d22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9974b95c5f454d22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9974B95C5F454D22,
        GROUP_NAME,
        "count_rust_statement_declaration_9974b95c5f454d22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9974b95c5f454d22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9974b95c5f454d22)]
    fn reference_9974b95c5f454d22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9974b95c5f454d22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_deb0e5e06e1076cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEB0E5E06E1076CD,
        GROUP_NAME,
        "count_javascript_let_const_b_deb0e5e06e1076cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_deb0e5e06e1076cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_deb0e5e06e1076cd)]
    fn native_deb0e5e06e1076cd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_deb0e5e06e1076cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_deb0e5e06e1076cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEB0E5E06E1076CD,
        GROUP_NAME,
        "count_rust_let_const_b_deb0e5e06e1076cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_deb0e5e06e1076cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_deb0e5e06e1076cd)]
    fn rust_deb0e5e06e1076cd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_deb0e5e06e1076cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_deb0e5e06e1076cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEB0E5E06E1076CD,
        GROUP_NAME,
        "count_rust_let_const_b_deb0e5e06e1076cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_deb0e5e06e1076cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_deb0e5e06e1076cd)]
    fn reference_deb0e5e06e1076cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_deb0e5e06e1076cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38c92e8037be751d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38C92E8037BE751D,
        GROUP_NAME,
        "count_rust_statement_declaration_functi_38c92e8037be751d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38c92e8037be751d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38c92e8037be751d)]
    fn rust_38c92e8037be751d(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38c92e8037be751d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38c92e8037be751d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38C92E8037BE751D,
        GROUP_NAME,
        "count_rust_statement_declaration_functi_38c92e8037be751d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38c92e8037be751d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38c92e8037be751d)]
    fn reference_38c92e8037be751d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38c92e8037be751d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb5622f7ab52a8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB5622F7AB52A8F,
        GROUP_NAME,
        "count_rust_r_n_r_n_efb5622f7ab52a8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb5622f7ab52a8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb5622f7ab52a8f)]
    fn rust_efb5622f7ab52a8f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb5622f7ab52a8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb5622f7ab52a8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB5622F7AB52A8F,
        GROUP_NAME,
        "count_rust_r_n_r_n_efb5622f7ab52a8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb5622f7ab52a8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb5622f7ab52a8f)]
    fn reference_efb5622f7ab52a8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb5622f7ab52a8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a7584937d603012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A7584937D603012,
        GROUP_NAME,
        "count_javascript_var_interface_enum_b_4a7584937d603012"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a7584937d603012)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a7584937d603012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a7584937d603012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a7584937d603012)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a7584937d603012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a7584937d603012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a7584937d603012)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a7584937d603012)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a7584937d603012)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a7584937d603012)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a7584937d603012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a7584937d603012)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a7584937d603012)]
    fn native_4a7584937d603012(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a7584937d603012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a7584937d603012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A7584937D603012,
        GROUP_NAME,
        "count_rust_var_interface_enum_b_4a7584937d603012"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a7584937d603012)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a7584937d603012)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a7584937d603012)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a7584937d603012)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a7584937d603012)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a7584937d603012)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a7584937d603012)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a7584937d603012)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a7584937d603012)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a7584937d603012)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a7584937d603012)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a7584937d603012)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a7584937d603012)]
    fn rust_4a7584937d603012(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a7584937d603012"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a7584937d603012(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A7584937D603012,
        GROUP_NAME,
        "count_rust_var_interface_enum_b_4a7584937d603012"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a7584937d603012)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a7584937d603012)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a7584937d603012)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a7584937d603012)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a7584937d603012)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a7584937d603012)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a7584937d603012)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a7584937d603012)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a7584937d603012)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a7584937d603012)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a7584937d603012)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a7584937d603012)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a7584937d603012)]
    fn reference_4a7584937d603012(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a7584937d603012"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63abe59ab428467a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63ABE59AB428467A, GROUP_NAME, "count_rust_a_z_63abe59ab428467a")]
    #[bench::empty(args = (0usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63abe59ab428467a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63abe59ab428467a)]
    fn rust_63abe59ab428467a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63abe59ab428467a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63abe59ab428467a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63ABE59AB428467A,
        GROUP_NAME,
        "count_rust_a_z_63abe59ab428467a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63abe59ab428467a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63abe59ab428467a)]
    fn reference_63abe59ab428467a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63abe59ab428467a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b86e2857d3e9b5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B86E2857D3E9B5F,
        GROUP_NAME,
        "count_rust_module_java_ecma_script_4b86e2857d3e9b5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b86e2857d3e9b5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b86e2857d3e9b5f)]
    fn rust_4b86e2857d3e9b5f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b86e2857d3e9b5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b86e2857d3e9b5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B86E2857D3E9B5F,
        GROUP_NAME,
        "count_rust_module_java_ecma_script_4b86e2857d3e9b5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b86e2857d3e9b5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b86e2857d3e9b5f)]
    fn reference_4b86e2857d3e9b5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b86e2857d3e9b5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8aaa038b2e804ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AAA038B2E804EA3,
        GROUP_NAME,
        "count_rust_pattern_8aaa038b2e804ea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8aaa038b2e804ea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8aaa038b2e804ea3)]
    fn rust_8aaa038b2e804ea3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8aaa038b2e804ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8aaa038b2e804ea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AAA038B2E804EA3,
        GROUP_NAME,
        "count_rust_pattern_8aaa038b2e804ea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8aaa038b2e804ea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8aaa038b2e804ea3)]
    fn reference_8aaa038b2e804ea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8aaa038b2e804ea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93cc657c431c52ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93CC657C431C52AB,
        GROUP_NAME,
        "count_rust_pattern_93cc657c431c52ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93cc657c431c52ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93cc657c431c52ab)]
    fn rust_93cc657c431c52ab(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93cc657c431c52ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93cc657c431c52ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93CC657C431C52AB,
        GROUP_NAME,
        "count_rust_pattern_93cc657c431c52ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93cc657c431c52ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93cc657c431c52ab)]
    fn reference_93cc657c431c52ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93cc657c431c52ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2a43a08fec6c739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2A43A08FEC6C739,
        GROUP_NAME,
        "count_rust_pattern_b2a43a08fec6c739"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2a43a08fec6c739)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2a43a08fec6c739)]
    fn rust_b2a43a08fec6c739(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2a43a08fec6c739"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2a43a08fec6c739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2A43A08FEC6C739,
        GROUP_NAME,
        "count_rust_pattern_b2a43a08fec6c739"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2a43a08fec6c739)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2a43a08fec6c739)]
    fn reference_b2a43a08fec6c739(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2a43a08fec6c739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be2886ff88e99123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE2886FF88E99123, GROUP_NAME, "count_rust_1_2_be2886ff88e99123")]
    #[bench::empty(args = (0usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be2886ff88e99123)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be2886ff88e99123)]
    fn rust_be2886ff88e99123(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be2886ff88e99123"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be2886ff88e99123(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE2886FF88E99123,
        GROUP_NAME,
        "count_rust_1_2_be2886ff88e99123"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be2886ff88e99123)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be2886ff88e99123)]
    fn reference_be2886ff88e99123(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be2886ff88e99123"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f49afc20161666d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F49AFC20161666D,
        GROUP_NAME,
        "count_rust_t_r_n_t_1f49afc20161666d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f49afc20161666d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f49afc20161666d)]
    fn rust_1f49afc20161666d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f49afc20161666d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f49afc20161666d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F49AFC20161666D,
        GROUP_NAME,
        "count_rust_t_r_n_t_1f49afc20161666d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f49afc20161666d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f49afc20161666d)]
    fn reference_1f49afc20161666d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f49afc20161666d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc922787a6080f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC922787A6080F11,
        GROUP_NAME,
        "count_rust_pattern_cc922787a6080f11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc922787a6080f11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc922787a6080f11)]
    fn rust_cc922787a6080f11(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc922787a6080f11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc922787a6080f11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC922787A6080F11,
        GROUP_NAME,
        "count_rust_pattern_cc922787a6080f11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc922787a6080f11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc922787a6080f11)]
    fn reference_cc922787a6080f11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc922787a6080f11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd5dca968ee136a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD5DCA968EE136A1,
        GROUP_NAME,
        "count_rust_rollup_plugin_fd5dca968ee136a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd5dca968ee136a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd5dca968ee136a1)]
    fn rust_fd5dca968ee136a1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd5dca968ee136a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd5dca968ee136a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD5DCA968EE136A1,
        GROUP_NAME,
        "count_rust_rollup_plugin_fd5dca968ee136a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd5dca968ee136a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd5dca968ee136a1)]
    fn reference_fd5dca968ee136a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd5dca968ee136a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb2e867f805d450b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB2E867F805D450B,
        GROUP_NAME,
        "count_rust_pattern_bb2e867f805d450b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb2e867f805d450b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb2e867f805d450b)]
    fn rust_bb2e867f805d450b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb2e867f805d450b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb2e867f805d450b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB2E867F805D450B,
        GROUP_NAME,
        "count_rust_pattern_bb2e867f805d450b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb2e867f805d450b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb2e867f805d450b)]
    fn reference_bb2e867f805d450b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb2e867f805d450b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_076c50f2d83813dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_076C50F2D83813DC,
        GROUP_NAME,
        "count_rust_html_element_076c50f2d83813dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_076c50f2d83813dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_076c50f2d83813dc)]
    fn rust_076c50f2d83813dc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_076c50f2d83813dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_076c50f2d83813dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_076C50F2D83813DC,
        GROUP_NAME,
        "count_rust_html_element_076c50f2d83813dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_076c50f2d83813dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_076c50f2d83813dc)]
    fn reference_076c50f2d83813dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_076c50f2d83813dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_244f338ba6e5becb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_244F338BA6E5BECB,
        GROUP_NAME,
        "count_rust_pattern_244f338ba6e5becb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_244f338ba6e5becb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_244f338ba6e5becb)]
    fn rust_244f338ba6e5becb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_244f338ba6e5becb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_244f338ba6e5becb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_244F338BA6E5BECB,
        GROUP_NAME,
        "count_rust_pattern_244f338ba6e5becb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_244f338ba6e5becb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_244f338ba6e5becb)]
    fn reference_244f338ba6e5becb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_244f338ba6e5becb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_279e1462657c1dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_279E1462657C1DC1, GROUP_NAME, "count_rust_n_n_279e1462657c1dc1")]
    #[bench::empty(args = (0usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_279e1462657c1dc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_279e1462657c1dc1)]
    fn rust_279e1462657c1dc1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_279e1462657c1dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_279e1462657c1dc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_279E1462657C1DC1,
        GROUP_NAME,
        "count_rust_n_n_279e1462657c1dc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_279e1462657c1dc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_279e1462657c1dc1)]
    fn reference_279e1462657c1dc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_279e1462657c1dc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4426f12bc84ce619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4426F12BC84CE619,
        GROUP_NAME,
        "count_rust_pattern_4426f12bc84ce619"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4426f12bc84ce619)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4426f12bc84ce619)]
    fn rust_4426f12bc84ce619(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4426f12bc84ce619"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4426f12bc84ce619(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4426F12BC84CE619,
        GROUP_NAME,
        "count_rust_pattern_4426f12bc84ce619"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4426f12bc84ce619)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4426f12bc84ce619)]
    fn reference_4426f12bc84ce619(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4426f12bc84ce619"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_633d3f5576a9e0e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_633D3F5576A9E0E9,
        GROUP_NAME,
        "count_rust_pattern_633d3f5576a9e0e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_633d3f5576a9e0e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_633d3f5576a9e0e9)]
    fn rust_633d3f5576a9e0e9(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_633d3f5576a9e0e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_633d3f5576a9e0e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_633D3F5576A9E0E9,
        GROUP_NAME,
        "count_rust_pattern_633d3f5576a9e0e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_633d3f5576a9e0e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_633d3f5576a9e0e9)]
    fn reference_633d3f5576a9e0e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_633d3f5576a9e0e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79884d38777b5079(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79884D38777B5079,
        GROUP_NAME,
        "count_rust_pattern_79884d38777b5079"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79884d38777b5079)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79884d38777b5079)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79884d38777b5079)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79884d38777b5079)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79884d38777b5079)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79884d38777b5079)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79884d38777b5079)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79884d38777b5079)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79884d38777b5079)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79884d38777b5079)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79884d38777b5079)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79884d38777b5079)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79884d38777b5079)]
    fn rust_79884d38777b5079(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79884d38777b5079"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79884d38777b5079(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79884D38777B5079,
        GROUP_NAME,
        "count_rust_pattern_79884d38777b5079"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79884d38777b5079)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79884d38777b5079)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79884d38777b5079)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79884d38777b5079)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79884d38777b5079)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79884d38777b5079)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79884d38777b5079)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79884d38777b5079)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79884d38777b5079)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79884d38777b5079)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79884d38777b5079)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79884d38777b5079)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79884d38777b5079)]
    fn reference_79884d38777b5079(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79884d38777b5079"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b0d238a3c4cfb88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B0D238A3C4CFB88,
        GROUP_NAME,
        "count_rust_pattern_8b0d238a3c4cfb88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b0d238a3c4cfb88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b0d238a3c4cfb88)]
    fn rust_8b0d238a3c4cfb88(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b0d238a3c4cfb88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b0d238a3c4cfb88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B0D238A3C4CFB88,
        GROUP_NAME,
        "count_rust_pattern_8b0d238a3c4cfb88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b0d238a3c4cfb88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b0d238a3c4cfb88)]
    fn reference_8b0d238a3c4cfb88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b0d238a3c4cfb88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e2eab857d9b1721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E2EAB857D9B1721,
        GROUP_NAME,
        "count_rust_pattern_9e2eab857d9b1721"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e2eab857d9b1721)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e2eab857d9b1721)]
    fn rust_9e2eab857d9b1721(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e2eab857d9b1721"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e2eab857d9b1721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E2EAB857D9B1721,
        GROUP_NAME,
        "count_rust_pattern_9e2eab857d9b1721"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e2eab857d9b1721)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e2eab857d9b1721)]
    fn reference_9e2eab857d9b1721(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e2eab857d9b1721"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e796be84e55d4dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E796BE84E55D4DC5,
        GROUP_NAME,
        "count_rust_pattern_e796be84e55d4dc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e796be84e55d4dc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e796be84e55d4dc5)]
    fn rust_e796be84e55d4dc5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e796be84e55d4dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e796be84e55d4dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E796BE84E55D4DC5,
        GROUP_NAME,
        "count_rust_pattern_e796be84e55d4dc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e796be84e55d4dc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e796be84e55d4dc5)]
    fn reference_e796be84e55d4dc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e796be84e55d4dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4473d20002c35ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4473D20002C35BA5,
        GROUP_NAME,
        "count_rust_program_function_4473d20002c35ba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4473d20002c35ba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4473d20002c35ba5)]
    fn rust_4473d20002c35ba5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4473d20002c35ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4473d20002c35ba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4473D20002C35BA5,
        GROUP_NAME,
        "count_rust_program_function_4473d20002c35ba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4473d20002c35ba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4473d20002c35ba5)]
    fn reference_4473d20002c35ba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4473d20002c35ba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6b495f73ce6454c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6B495F73CE6454C,
        GROUP_NAME,
        "count_rust_eval_inline_f6b495f73ce6454c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6b495f73ce6454c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6b495f73ce6454c)]
    fn rust_f6b495f73ce6454c(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6b495f73ce6454c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6b495f73ce6454c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6B495F73CE6454C,
        GROUP_NAME,
        "count_rust_eval_inline_f6b495f73ce6454c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6b495f73ce6454c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6b495f73ce6454c)]
    fn reference_f6b495f73ce6454c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6b495f73ce6454c"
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
                criterion::BenchmarkId::new(RUST_4B4F159410F7C648.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b4f159410f7c648(regime);
                    bencher.iter(|| rust_4b4f159410f7c648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B4F159410F7C648.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b4f159410f7c648(regime);
                    bencher.iter(|| reference_4b4f159410f7c648(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2CD3718778C47D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2cd3718778c47d7(regime);
                    bencher.iter(|| rust_f2cd3718778c47d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2CD3718778C47D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2cd3718778c47d7(regime);
                    bencher.iter(|| reference_f2cd3718778c47d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B933587172030040.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b933587172030040(regime);
                    bencher.iter(|| rust_b933587172030040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B933587172030040.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b933587172030040(regime);
                    bencher.iter(|| reference_b933587172030040(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D23BC121E80D8E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d23bc121e80d8e1(regime);
                    bencher.iter(|| rust_3d23bc121e80d8e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D23BC121E80D8E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d23bc121e80d8e1(regime);
                    bencher.iter(|| reference_3d23bc121e80d8e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFA227B293D8D46B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfa227b293d8d46b(regime);
                    bencher.iter(|| rust_cfa227b293d8d46b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFA227B293D8D46B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfa227b293d8d46b(regime);
                    bencher.iter(|| reference_cfa227b293d8d46b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35EF91D954D16A00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35ef91d954d16a00(regime);
                    bencher.iter(|| rust_35ef91d954d16a00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35EF91D954D16A00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35ef91d954d16a00(regime);
                    bencher.iter(|| reference_35ef91d954d16a00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9974B95C5F454D22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9974b95c5f454d22(regime);
                    bencher.iter(|| rust_9974b95c5f454d22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9974B95C5F454D22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9974b95c5f454d22(regime);
                    bencher.iter(|| reference_9974b95c5f454d22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEB0E5E06E1076CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_deb0e5e06e1076cd(regime);
                    bencher.iter(|| native_deb0e5e06e1076cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEB0E5E06E1076CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_deb0e5e06e1076cd(regime);
                    bencher.iter(|| rust_deb0e5e06e1076cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEB0E5E06E1076CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_deb0e5e06e1076cd(regime);
                    bencher.iter(|| reference_deb0e5e06e1076cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38C92E8037BE751D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38c92e8037be751d(regime);
                    bencher.iter(|| rust_38c92e8037be751d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38C92E8037BE751D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38c92e8037be751d(regime);
                    bencher.iter(|| reference_38c92e8037be751d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB5622F7AB52A8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb5622f7ab52a8f(regime);
                    bencher.iter(|| rust_efb5622f7ab52a8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB5622F7AB52A8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb5622f7ab52a8f(regime);
                    bencher.iter(|| reference_efb5622f7ab52a8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A7584937D603012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a7584937d603012(regime);
                    bencher.iter(|| native_4a7584937d603012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A7584937D603012.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a7584937d603012(regime);
                    bencher.iter(|| rust_4a7584937d603012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A7584937D603012.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a7584937d603012(regime);
                    bencher.iter(|| reference_4a7584937d603012(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63ABE59AB428467A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63abe59ab428467a(regime);
                    bencher.iter(|| rust_63abe59ab428467a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63ABE59AB428467A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63abe59ab428467a(regime);
                    bencher.iter(|| reference_63abe59ab428467a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B86E2857D3E9B5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b86e2857d3e9b5f(regime);
                    bencher.iter(|| rust_4b86e2857d3e9b5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B86E2857D3E9B5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b86e2857d3e9b5f(regime);
                    bencher.iter(|| reference_4b86e2857d3e9b5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AAA038B2E804EA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8aaa038b2e804ea3(regime);
                    bencher.iter(|| rust_8aaa038b2e804ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AAA038B2E804EA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8aaa038b2e804ea3(regime);
                    bencher.iter(|| reference_8aaa038b2e804ea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93CC657C431C52AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93cc657c431c52ab(regime);
                    bencher.iter(|| rust_93cc657c431c52ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93CC657C431C52AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93cc657c431c52ab(regime);
                    bencher.iter(|| reference_93cc657c431c52ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2A43A08FEC6C739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2a43a08fec6c739(regime);
                    bencher.iter(|| rust_b2a43a08fec6c739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2A43A08FEC6C739.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2a43a08fec6c739(regime);
                    bencher.iter(|| reference_b2a43a08fec6c739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE2886FF88E99123.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be2886ff88e99123(regime);
                    bencher.iter(|| rust_be2886ff88e99123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE2886FF88E99123.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be2886ff88e99123(regime);
                    bencher.iter(|| reference_be2886ff88e99123(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F49AFC20161666D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f49afc20161666d(regime);
                    bencher.iter(|| rust_1f49afc20161666d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F49AFC20161666D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f49afc20161666d(regime);
                    bencher.iter(|| reference_1f49afc20161666d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC922787A6080F11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc922787a6080f11(regime);
                    bencher.iter(|| rust_cc922787a6080f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC922787A6080F11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc922787a6080f11(regime);
                    bencher.iter(|| reference_cc922787a6080f11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD5DCA968EE136A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd5dca968ee136a1(regime);
                    bencher.iter(|| rust_fd5dca968ee136a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD5DCA968EE136A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd5dca968ee136a1(regime);
                    bencher.iter(|| reference_fd5dca968ee136a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB2E867F805D450B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb2e867f805d450b(regime);
                    bencher.iter(|| rust_bb2e867f805d450b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB2E867F805D450B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb2e867f805d450b(regime);
                    bencher.iter(|| reference_bb2e867f805d450b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_076C50F2D83813DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_076c50f2d83813dc(regime);
                    bencher.iter(|| rust_076c50f2d83813dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_076C50F2D83813DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_076c50f2d83813dc(regime);
                    bencher.iter(|| reference_076c50f2d83813dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_244F338BA6E5BECB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_244f338ba6e5becb(regime);
                    bencher.iter(|| rust_244f338ba6e5becb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_244F338BA6E5BECB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_244f338ba6e5becb(regime);
                    bencher.iter(|| reference_244f338ba6e5becb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_279E1462657C1DC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_279e1462657c1dc1(regime);
                    bencher.iter(|| rust_279e1462657c1dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_279E1462657C1DC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_279e1462657c1dc1(regime);
                    bencher.iter(|| reference_279e1462657c1dc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4426F12BC84CE619.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4426f12bc84ce619(regime);
                    bencher.iter(|| rust_4426f12bc84ce619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4426F12BC84CE619.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4426f12bc84ce619(regime);
                    bencher.iter(|| reference_4426f12bc84ce619(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_633D3F5576A9E0E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_633d3f5576a9e0e9(regime);
                    bencher.iter(|| rust_633d3f5576a9e0e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_633D3F5576A9E0E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_633d3f5576a9e0e9(regime);
                    bencher.iter(|| reference_633d3f5576a9e0e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79884D38777B5079.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79884d38777b5079(regime);
                    bencher.iter(|| rust_79884d38777b5079(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79884D38777B5079.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79884d38777b5079(regime);
                    bencher.iter(|| reference_79884d38777b5079(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B0D238A3C4CFB88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b0d238a3c4cfb88(regime);
                    bencher.iter(|| rust_8b0d238a3c4cfb88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B0D238A3C4CFB88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b0d238a3c4cfb88(regime);
                    bencher.iter(|| reference_8b0d238a3c4cfb88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E2EAB857D9B1721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e2eab857d9b1721(regime);
                    bencher.iter(|| rust_9e2eab857d9b1721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E2EAB857D9B1721.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e2eab857d9b1721(regime);
                    bencher.iter(|| reference_9e2eab857d9b1721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E796BE84E55D4DC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e796be84e55d4dc5(regime);
                    bencher.iter(|| rust_e796be84e55d4dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E796BE84E55D4DC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e796be84e55d4dc5(regime);
                    bencher.iter(|| reference_e796be84e55d4dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4473D20002C35BA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4473d20002c35ba5(regime);
                    bencher.iter(|| rust_4473d20002c35ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4473D20002C35BA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4473d20002c35ba5(regime);
                    bencher.iter(|| reference_4473d20002c35ba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6B495F73CE6454C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6b495f73ce6454c(regime);
                    bencher.iter(|| rust_f6b495f73ce6454c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6B495F73CE6454C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6b495f73ce6454c(regime);
                    bencher.iter(|| reference_f6b495f73ce6454c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4B4F159410F7C648 , REFERENCE_4B4F159410F7C648 , RUST_F2CD3718778C47D7 , REFERENCE_F2CD3718778C47D7 , RUST_B933587172030040 , REFERENCE_B933587172030040 , RUST_3D23BC121E80D8E1 , REFERENCE_3D23BC121E80D8E1 , RUST_CFA227B293D8D46B , REFERENCE_CFA227B293D8D46B , RUST_35EF91D954D16A00 , REFERENCE_35EF91D954D16A00 , RUST_9974B95C5F454D22 , REFERENCE_9974B95C5F454D22 , NATIVE_DEB0E5E06E1076CD , RUST_DEB0E5E06E1076CD , REFERENCE_DEB0E5E06E1076CD , RUST_38C92E8037BE751D , REFERENCE_38C92E8037BE751D , RUST_EFB5622F7AB52A8F , REFERENCE_EFB5622F7AB52A8F , NATIVE_4A7584937D603012 , RUST_4A7584937D603012 , REFERENCE_4A7584937D603012 , RUST_63ABE59AB428467A , REFERENCE_63ABE59AB428467A , RUST_4B86E2857D3E9B5F , REFERENCE_4B86E2857D3E9B5F , RUST_8AAA038B2E804EA3 , REFERENCE_8AAA038B2E804EA3 , RUST_93CC657C431C52AB , REFERENCE_93CC657C431C52AB , RUST_B2A43A08FEC6C739 , REFERENCE_B2A43A08FEC6C739 , RUST_BE2886FF88E99123 , REFERENCE_BE2886FF88E99123 , RUST_1F49AFC20161666D , REFERENCE_1F49AFC20161666D , RUST_CC922787A6080F11 , REFERENCE_CC922787A6080F11 , RUST_FD5DCA968EE136A1 , REFERENCE_FD5DCA968EE136A1 , RUST_BB2E867F805D450B , REFERENCE_BB2E867F805D450B , RUST_076C50F2D83813DC , REFERENCE_076C50F2D83813DC , RUST_244F338BA6E5BECB , REFERENCE_244F338BA6E5BECB , RUST_279E1462657C1DC1 , REFERENCE_279E1462657C1DC1 , RUST_4426F12BC84CE619 , REFERENCE_4426F12BC84CE619 , RUST_633D3F5576A9E0E9 , REFERENCE_633D3F5576A9E0E9 , RUST_79884D38777B5079 , REFERENCE_79884D38777B5079 , RUST_8B0D238A3C4CFB88 , REFERENCE_8B0D238A3C4CFB88 , RUST_9E2EAB857D9B1721 , REFERENCE_9E2EAB857D9B1721 , RUST_E796BE84E55D4DC5 , REFERENCE_E796BE84E55D4DC5 , RUST_4473D20002C35BA5 , REFERENCE_4473D20002C35BA5 , RUST_F6B495F73CE6454C , REFERENCE_F6B495F73CE6454C] , } , } ,);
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
