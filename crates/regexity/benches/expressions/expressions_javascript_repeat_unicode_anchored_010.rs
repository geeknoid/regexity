//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_repeat_unicode_anchored_010";
regexity::regex!(Native0, "^-.*", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^-.*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^#[^\\r\\n]*", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^#[^\\r\\n]*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\*\\s*", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\*\\s*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\/\\/[^\\r\\n]*", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\/\\/[^\\r\\n]*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^#!.*", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^#!.*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\+.*", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\+.*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\*\\s*$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\*\\s*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^export default MDXContent;\\s*$",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^export default MDXContent;\\s*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^@layer\\s*$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^@layer\\s*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\.\\/.*$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\.\\/.*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^node:.*$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^node:.*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^blob:.*$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^blob:.*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^ref:\\s*refs\\/heads\\/(.+)",
    dialect = JavaScript
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^ref:\\s*refs\\/heads\\/(.+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^#\\s*cmd-shim-target=(.+)$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^#\\s*cmd-shim-target=(.+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\\{\\s*\\/\\*(.*)\\*\\/\\s*\\}",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\{\\s*\\/\\*(.*)\\*\\/\\s*\\}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^Bump .* and ", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^Bump .* and ", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^async\\s*\\(", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^async\\s*\\(", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^@.*\\/", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^@.*\\/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^data:[^,]*,", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^data:[^,]*,", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^semver exclusivity .*\\n", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^semver exclusivity .*\\n", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^Update dependency .* to ", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^Update dependency .* to ", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^<!\\s*\\[endif\\]$", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^<!\\s*\\[endif\\]$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^three\\.webgpu.*\\.js$", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^three\\.webgpu.*\\.js$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\(\\s*\\)$", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\(\\s*\\)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^<!--[\\s\\S]*-->$", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^<!--[\\s\\S]*-->$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^url\\(.*\\)$", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^url\\(.*\\)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^<!--.*-->$", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^<!--.*-->$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^Identifier `.*` has already been declared$",
    dialect = JavaScript
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^Identifier `.*` has already been declared$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\".*\"$", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\".*\"$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\.\\w*rc$", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\.\\w*rc$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^style\\s*=\\s*([^\\\"\\'>\\s]+)",
    dialect = JavaScript
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^style\\s*=\\s*([^\\\"\\'>\\s]+)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^data:.*,.*$", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^data:.*,.*$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10333usize,
        id: "8054244d674110dc",
        pattern: "^-.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/format-diff.js",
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
        index: 8693usize,
        id: "975e433aebcdbf44",
        pattern: "^#[^\\r\\n]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 11755usize,
        id: "af3cba967964c744",
        pattern: "^\\*\\s*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/migrate/index.js",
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
        index: 11832usize,
        id: "bbf1e56fd1c937e3",
        pattern: "^\\/\\/[^\\r\\n]*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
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
        index: 8651usize,
        id: "e526f632fd1cc8c1",
        pattern: "^#!.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-transform/src/ScriptTransformer.ts",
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
        index: 11763usize,
        id: "e692741eef1f16dc",
        pattern: "^\\+.*",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/format-diff.js",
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
        index: 11756usize,
        id: "28f86db0463ec820",
        pattern: "^\\*\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rules/multiline-comment-style.js",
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
        index: 12504usize,
        id: "85d7aa3d8096c4a0",
        pattern: "^export default MDXContent;\\s*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/mdx/src/satteri/index.ts",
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
        index: 10662usize,
        id: "8babbcd0108944a7",
        pattern: "^@layer\\s*$",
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
        index: 11794usize,
        id: "9d3a9370116b9ece",
        pattern: "^\\.\\/.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/ImportMetaContextDependencyParserPlugin.js",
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
        index: 12736usize,
        id: "e94c1a85fe66eb9b",
        pattern: "^node:.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/netlify/src/index.ts",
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
        index: 12400usize,
        id: "ef9b9431af42dff8",
        pattern: "^blob:.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/LoaderUtils.js",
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
        index: 12819usize,
        id: "c2a2a6bb01777282",
        pattern: "^ref:\\s*refs\\/heads\\/(.+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/network/git-utils/src/index.ts",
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
        index: 8694usize,
        id: "24cc64191f7d5c56",
        pattern: "^#\\s*cmd-shim-target=(.+)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/engine/pm/commands/src/self-updater/selfUpdate.ts",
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
        index: 12329usize,
        id: "2626c752b73f8334",
        pattern: "^\\{\\s*\\/\\*(.*)\\*\\/\\s*\\}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/parse/mdx.js",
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
        index: 10683usize,
        id: "285d25f08cf53d82",
        pattern: "^Bump .* and ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 12388usize,
        id: "67e7f3fe3d78166c",
        pattern: "^async\\s*\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/puppeteer-core/src/util/Function.ts",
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
        index: 10641usize,
        id: "a6becefebda7165a",
        pattern: "^@.*\\/",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/shared/naming.js",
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
        index: 12453usize,
        id: "a7e05130ed5cb9bd",
        pattern: "^data:[^,]*,",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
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
        index: 12841usize,
        id: "d06970aeac1bdb54",
        pattern: "^semver exclusivity .*\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-compat/extra/typescript/gen-typescript-patch.js",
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
        index: 10880usize,
        id: "de3f5d9fa6bdbb7c",
        pattern: "^Update dependency .* to ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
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
        index: 10559usize,
        id: "0e80461c985f2859",
        pattern: "^<!\\s*\\[endif\\]$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-html/parse/conditional-comment.js",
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
        index: 12880usize,
        id: "1920aa0bcd1df048",
        pattern: "^three\\.webgpu.*\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/StackTrace.js",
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
        index: 11734usize,
        id: "383cc2c07709aebb",
        pattern: "^\\(\\s*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-css/utilities/index.js",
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
        index: 10553usize,
        id: "45cd06bbd9871fca",
        pattern: "^<!--[\\s\\S]*-->$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/packages/server-renderer/src/helpers/ssrRenderSlot.ts",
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
        index: 12892usize,
        id: "4fe4978f1661f8e3",
        pattern: "^url\\(.*\\)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/infer-data-type.ts",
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
        index: 10552usize,
        id: "a27aefa25fd8a3bc",
        pattern: "^<!--.*-->$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 10782usize,
        id: "ad4ced12de5136c2",
        pattern: "^Identifier `.*` has already been declared$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-js/parse/oxc.js",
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
        index: 8623usize,
        id: "ce9bcea018b1415b",
        pattern: "^\".*\"$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/arborist/lib/yarn-lock.js",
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
        index: 11798usize,
        id: "fff5b2b59c51b815",
        pattern: "^\\.\\w*rc$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/parcel-bundler/parcel/blob/59484858a1a0bcbb71f74088956bb437a2db6505/packages/dev/repl/src/components/Editor.js",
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
        index: 12858usize,
        id: "50e86ddc94a63699",
        pattern: "^style\\s*=\\s*([^\\\"\\'>\\s]+)",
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
        index: 12450usize,
        id: "79eb06f899561cd1",
        pattern: "^data:.*,.*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/loaders/LoaderUtils.js",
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
    fn setup_native_8054244d674110dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8054244D674110DC,
        GROUP_NAME,
        "count_javascript_pattern_8054244d674110dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8054244d674110dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8054244d674110dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8054244d674110dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8054244d674110dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8054244d674110dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8054244d674110dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8054244d674110dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8054244d674110dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8054244d674110dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8054244d674110dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8054244d674110dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8054244d674110dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8054244d674110dc)]
    fn native_8054244d674110dc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8054244d674110dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8054244d674110dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8054244D674110DC,
        GROUP_NAME,
        "count_rust_pattern_8054244d674110dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8054244d674110dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8054244d674110dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8054244d674110dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8054244d674110dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8054244d674110dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8054244d674110dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8054244d674110dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8054244d674110dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8054244d674110dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8054244d674110dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8054244d674110dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8054244d674110dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8054244d674110dc)]
    fn rust_8054244d674110dc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8054244d674110dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8054244d674110dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8054244D674110DC,
        GROUP_NAME,
        "count_rust_pattern_8054244d674110dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8054244d674110dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8054244d674110dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8054244d674110dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8054244d674110dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8054244d674110dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8054244d674110dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8054244d674110dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8054244d674110dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8054244d674110dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8054244d674110dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8054244d674110dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8054244d674110dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8054244d674110dc)]
    fn reference_8054244d674110dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8054244d674110dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_975e433aebcdbf44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_975E433AEBCDBF44, GROUP_NAME, "count_rust_r_n_975e433aebcdbf44")]
    #[bench::empty(args = (0usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_975e433aebcdbf44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_975e433aebcdbf44)]
    fn rust_975e433aebcdbf44(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_975e433aebcdbf44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_975e433aebcdbf44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_975E433AEBCDBF44,
        GROUP_NAME,
        "count_rust_r_n_975e433aebcdbf44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_975e433aebcdbf44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_975e433aebcdbf44)]
    fn reference_975e433aebcdbf44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_975e433aebcdbf44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af3cba967964c744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF3CBA967964C744,
        GROUP_NAME,
        "count_javascript_s_af3cba967964c744"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af3cba967964c744)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af3cba967964c744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af3cba967964c744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af3cba967964c744)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af3cba967964c744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af3cba967964c744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af3cba967964c744)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af3cba967964c744)]
    #[bench::space_run(args = (8usize), setup = setup_native_af3cba967964c744)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af3cba967964c744)]
    #[bench::alternating(args = (10usize), setup = setup_native_af3cba967964c744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af3cba967964c744)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af3cba967964c744)]
    fn native_af3cba967964c744(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af3cba967964c744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af3cba967964c744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AF3CBA967964C744, GROUP_NAME, "count_rust_s_af3cba967964c744")]
    #[bench::empty(args = (0usize), setup = setup_rust_af3cba967964c744)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af3cba967964c744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af3cba967964c744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af3cba967964c744)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af3cba967964c744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af3cba967964c744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af3cba967964c744)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af3cba967964c744)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af3cba967964c744)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af3cba967964c744)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af3cba967964c744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af3cba967964c744)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af3cba967964c744)]
    fn rust_af3cba967964c744(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af3cba967964c744"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af3cba967964c744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF3CBA967964C744,
        GROUP_NAME,
        "count_rust_s_af3cba967964c744"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af3cba967964c744)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af3cba967964c744)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af3cba967964c744)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af3cba967964c744)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af3cba967964c744)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af3cba967964c744)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af3cba967964c744)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af3cba967964c744)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af3cba967964c744)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af3cba967964c744)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af3cba967964c744)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af3cba967964c744)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af3cba967964c744)]
    fn reference_af3cba967964c744(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af3cba967964c744"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbf1e56fd1c937e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BBF1E56FD1C937E3, GROUP_NAME, "count_rust_r_n_bbf1e56fd1c937e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbf1e56fd1c937e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbf1e56fd1c937e3)]
    fn rust_bbf1e56fd1c937e3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbf1e56fd1c937e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbf1e56fd1c937e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBF1E56FD1C937E3,
        GROUP_NAME,
        "count_rust_r_n_bbf1e56fd1c937e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbf1e56fd1c937e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbf1e56fd1c937e3)]
    fn reference_bbf1e56fd1c937e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbf1e56fd1c937e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e526f632fd1cc8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E526F632FD1CC8C1,
        GROUP_NAME,
        "count_javascript_pattern_e526f632fd1cc8c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e526f632fd1cc8c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e526f632fd1cc8c1)]
    fn native_e526f632fd1cc8c1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e526f632fd1cc8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e526f632fd1cc8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E526F632FD1CC8C1,
        GROUP_NAME,
        "count_rust_pattern_e526f632fd1cc8c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e526f632fd1cc8c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e526f632fd1cc8c1)]
    fn rust_e526f632fd1cc8c1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e526f632fd1cc8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e526f632fd1cc8c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E526F632FD1CC8C1,
        GROUP_NAME,
        "count_rust_pattern_e526f632fd1cc8c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e526f632fd1cc8c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e526f632fd1cc8c1)]
    fn reference_e526f632fd1cc8c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e526f632fd1cc8c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e692741eef1f16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E692741EEF1F16DC,
        GROUP_NAME,
        "count_javascript_pattern_e692741eef1f16dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e692741eef1f16dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e692741eef1f16dc)]
    fn native_e692741eef1f16dc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e692741eef1f16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e692741eef1f16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E692741EEF1F16DC,
        GROUP_NAME,
        "count_rust_pattern_e692741eef1f16dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e692741eef1f16dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e692741eef1f16dc)]
    fn rust_e692741eef1f16dc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e692741eef1f16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e692741eef1f16dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E692741EEF1F16DC,
        GROUP_NAME,
        "count_rust_pattern_e692741eef1f16dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e692741eef1f16dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e692741eef1f16dc)]
    fn reference_e692741eef1f16dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e692741eef1f16dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28f86db0463ec820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28F86DB0463EC820,
        GROUP_NAME,
        "count_javascript_s_28f86db0463ec820"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28f86db0463ec820)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28f86db0463ec820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28f86db0463ec820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28f86db0463ec820)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28f86db0463ec820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28f86db0463ec820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28f86db0463ec820)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28f86db0463ec820)]
    #[bench::space_run(args = (8usize), setup = setup_native_28f86db0463ec820)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28f86db0463ec820)]
    #[bench::alternating(args = (10usize), setup = setup_native_28f86db0463ec820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28f86db0463ec820)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28f86db0463ec820)]
    fn native_28f86db0463ec820(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28f86db0463ec820"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28f86db0463ec820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_28F86DB0463EC820, GROUP_NAME, "count_rust_s_28f86db0463ec820")]
    #[bench::empty(args = (0usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28f86db0463ec820)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28f86db0463ec820)]
    fn rust_28f86db0463ec820(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28f86db0463ec820"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f86db0463ec820(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F86DB0463EC820,
        GROUP_NAME,
        "count_rust_s_28f86db0463ec820"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f86db0463ec820)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f86db0463ec820)]
    fn reference_28f86db0463ec820(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f86db0463ec820"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85d7aa3d8096c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85D7AA3D8096C4A0,
        GROUP_NAME,
        "count_javascript_export_default_mdxcontent_s_85d7aa3d8096c4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85d7aa3d8096c4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85d7aa3d8096c4a0)]
    fn native_85d7aa3d8096c4a0(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85d7aa3d8096c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85d7aa3d8096c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85D7AA3D8096C4A0,
        GROUP_NAME,
        "count_rust_export_default_mdxcontent_s_85d7aa3d8096c4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85d7aa3d8096c4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85d7aa3d8096c4a0)]
    fn rust_85d7aa3d8096c4a0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85d7aa3d8096c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85d7aa3d8096c4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85D7AA3D8096C4A0,
        GROUP_NAME,
        "count_rust_export_default_mdxcontent_s_85d7aa3d8096c4a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85d7aa3d8096c4a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85d7aa3d8096c4a0)]
    fn reference_85d7aa3d8096c4a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85d7aa3d8096c4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8babbcd0108944a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BABBCD0108944A7,
        GROUP_NAME,
        "count_javascript_layer_s_8babbcd0108944a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8babbcd0108944a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8babbcd0108944a7)]
    fn native_8babbcd0108944a7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8babbcd0108944a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8babbcd0108944a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BABBCD0108944A7,
        GROUP_NAME,
        "count_rust_layer_s_8babbcd0108944a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8babbcd0108944a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8babbcd0108944a7)]
    fn rust_8babbcd0108944a7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8babbcd0108944a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8babbcd0108944a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BABBCD0108944A7,
        GROUP_NAME,
        "count_rust_layer_s_8babbcd0108944a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8babbcd0108944a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8babbcd0108944a7)]
    fn reference_8babbcd0108944a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8babbcd0108944a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d3a9370116b9ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D3A9370116B9ECE,
        GROUP_NAME,
        "count_javascript_pattern_9d3a9370116b9ece"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d3a9370116b9ece)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d3a9370116b9ece)]
    fn native_9d3a9370116b9ece(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d3a9370116b9ece"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d3a9370116b9ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D3A9370116B9ECE,
        GROUP_NAME,
        "count_rust_pattern_9d3a9370116b9ece"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d3a9370116b9ece)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d3a9370116b9ece)]
    fn rust_9d3a9370116b9ece(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d3a9370116b9ece"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d3a9370116b9ece(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D3A9370116B9ECE,
        GROUP_NAME,
        "count_rust_pattern_9d3a9370116b9ece"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d3a9370116b9ece)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d3a9370116b9ece)]
    fn reference_9d3a9370116b9ece(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d3a9370116b9ece"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e94c1a85fe66eb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E94C1A85FE66EB9B,
        GROUP_NAME,
        "count_javascript_node_e94c1a85fe66eb9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e94c1a85fe66eb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e94c1a85fe66eb9b)]
    fn native_e94c1a85fe66eb9b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e94c1a85fe66eb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e94c1a85fe66eb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E94C1A85FE66EB9B, GROUP_NAME, "count_rust_node_e94c1a85fe66eb9b")]
    #[bench::empty(args = (0usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e94c1a85fe66eb9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e94c1a85fe66eb9b)]
    fn rust_e94c1a85fe66eb9b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e94c1a85fe66eb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e94c1a85fe66eb9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E94C1A85FE66EB9B,
        GROUP_NAME,
        "count_rust_node_e94c1a85fe66eb9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e94c1a85fe66eb9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e94c1a85fe66eb9b)]
    fn reference_e94c1a85fe66eb9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e94c1a85fe66eb9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef9b9431af42dff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF9B9431AF42DFF8,
        GROUP_NAME,
        "count_javascript_blob_ef9b9431af42dff8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef9b9431af42dff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef9b9431af42dff8)]
    fn native_ef9b9431af42dff8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef9b9431af42dff8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef9b9431af42dff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF9B9431AF42DFF8, GROUP_NAME, "count_rust_blob_ef9b9431af42dff8")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef9b9431af42dff8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef9b9431af42dff8)]
    fn rust_ef9b9431af42dff8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef9b9431af42dff8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef9b9431af42dff8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF9B9431AF42DFF8,
        GROUP_NAME,
        "count_rust_blob_ef9b9431af42dff8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef9b9431af42dff8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef9b9431af42dff8)]
    fn reference_ef9b9431af42dff8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef9b9431af42dff8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2a2a6bb01777282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2A2A6BB01777282,
        GROUP_NAME,
        "count_javascript_ref_s_refs_heads_c2a2a6bb01777282"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2a2a6bb01777282)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2a2a6bb01777282)]
    fn native_c2a2a6bb01777282(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2a2a6bb01777282"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2a2a6bb01777282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2A2A6BB01777282,
        GROUP_NAME,
        "count_rust_ref_s_refs_heads_c2a2a6bb01777282"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2a2a6bb01777282)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2a2a6bb01777282)]
    fn rust_c2a2a6bb01777282(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2a2a6bb01777282"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2a2a6bb01777282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2A2A6BB01777282,
        GROUP_NAME,
        "count_rust_ref_s_refs_heads_c2a2a6bb01777282"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2a2a6bb01777282)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2a2a6bb01777282)]
    fn reference_c2a2a6bb01777282(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2a2a6bb01777282"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24cc64191f7d5c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24CC64191F7D5C56,
        GROUP_NAME,
        "count_javascript_s_cmd_shim_target_24cc64191f7d5c56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::space_run(args = (8usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::alternating(args = (10usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24cc64191f7d5c56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24cc64191f7d5c56)]
    fn native_24cc64191f7d5c56(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24cc64191f7d5c56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24cc64191f7d5c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24CC64191F7D5C56,
        GROUP_NAME,
        "count_rust_s_cmd_shim_target_24cc64191f7d5c56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24cc64191f7d5c56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24cc64191f7d5c56)]
    fn rust_24cc64191f7d5c56(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24cc64191f7d5c56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24cc64191f7d5c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24CC64191F7D5C56,
        GROUP_NAME,
        "count_rust_s_cmd_shim_target_24cc64191f7d5c56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24cc64191f7d5c56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24cc64191f7d5c56)]
    fn reference_24cc64191f7d5c56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24cc64191f7d5c56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2626c752b73f8334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2626C752B73F8334,
        GROUP_NAME,
        "count_javascript_s_s_2626c752b73f8334"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2626c752b73f8334)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2626c752b73f8334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2626c752b73f8334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2626c752b73f8334)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2626c752b73f8334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2626c752b73f8334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2626c752b73f8334)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2626c752b73f8334)]
    #[bench::space_run(args = (8usize), setup = setup_native_2626c752b73f8334)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2626c752b73f8334)]
    #[bench::alternating(args = (10usize), setup = setup_native_2626c752b73f8334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2626c752b73f8334)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2626c752b73f8334)]
    fn native_2626c752b73f8334(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2626c752b73f8334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2626c752b73f8334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2626C752B73F8334, GROUP_NAME, "count_rust_s_s_2626c752b73f8334")]
    #[bench::empty(args = (0usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2626c752b73f8334)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2626c752b73f8334)]
    fn rust_2626c752b73f8334(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2626c752b73f8334"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2626c752b73f8334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2626C752B73F8334,
        GROUP_NAME,
        "count_rust_s_s_2626c752b73f8334"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2626c752b73f8334)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2626c752b73f8334)]
    fn reference_2626c752b73f8334(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2626c752b73f8334"
        );
        std::hint::black_box(result)
    }
    fn setup_native_285d25f08cf53d82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_285D25F08CF53D82,
        GROUP_NAME,
        "count_javascript_bump_and_285d25f08cf53d82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::space_run(args = (8usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::alternating(args = (10usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_285d25f08cf53d82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_285d25f08cf53d82)]
    fn native_285d25f08cf53d82(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_285d25f08cf53d82"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_285d25f08cf53d82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_285D25F08CF53D82,
        GROUP_NAME,
        "count_rust_bump_and_285d25f08cf53d82"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::space_run(args = (8usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::alternating(args = (10usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_285d25f08cf53d82)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_285d25f08cf53d82)]
    fn rust_285d25f08cf53d82(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_285d25f08cf53d82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_285d25f08cf53d82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_285D25F08CF53D82,
        GROUP_NAME,
        "count_rust_bump_and_285d25f08cf53d82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_285d25f08cf53d82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_285d25f08cf53d82)]
    fn reference_285d25f08cf53d82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_285d25f08cf53d82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67e7f3fe3d78166c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67E7F3FE3D78166C,
        GROUP_NAME,
        "count_javascript_async_s_67e7f3fe3d78166c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::space_run(args = (8usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::alternating(args = (10usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67e7f3fe3d78166c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67e7f3fe3d78166c)]
    fn native_67e7f3fe3d78166c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67e7f3fe3d78166c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67e7f3fe3d78166c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67E7F3FE3D78166C,
        GROUP_NAME,
        "count_rust_async_s_67e7f3fe3d78166c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67e7f3fe3d78166c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67e7f3fe3d78166c)]
    fn rust_67e7f3fe3d78166c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67e7f3fe3d78166c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67e7f3fe3d78166c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67E7F3FE3D78166C,
        GROUP_NAME,
        "count_rust_async_s_67e7f3fe3d78166c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67e7f3fe3d78166c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67e7f3fe3d78166c)]
    fn reference_67e7f3fe3d78166c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67e7f3fe3d78166c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6becefebda7165a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6BECEFEBDA7165A,
        GROUP_NAME,
        "count_javascript_pattern_a6becefebda7165a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6becefebda7165a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6becefebda7165a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6becefebda7165a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6becefebda7165a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6becefebda7165a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6becefebda7165a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6becefebda7165a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6becefebda7165a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6becefebda7165a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6becefebda7165a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6becefebda7165a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6becefebda7165a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6becefebda7165a)]
    fn native_a6becefebda7165a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6becefebda7165a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6becefebda7165a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6BECEFEBDA7165A,
        GROUP_NAME,
        "count_rust_pattern_a6becefebda7165a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6becefebda7165a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6becefebda7165a)]
    fn rust_a6becefebda7165a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6becefebda7165a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6becefebda7165a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6BECEFEBDA7165A,
        GROUP_NAME,
        "count_rust_pattern_a6becefebda7165a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6becefebda7165a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6becefebda7165a)]
    fn reference_a6becefebda7165a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6becefebda7165a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7e05130ed5cb9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7E05130ED5CB9BD, GROUP_NAME, "count_rust_data_a7e05130ed5cb9bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7e05130ed5cb9bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7e05130ed5cb9bd)]
    fn rust_a7e05130ed5cb9bd(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7e05130ed5cb9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7e05130ed5cb9bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7E05130ED5CB9BD,
        GROUP_NAME,
        "count_rust_data_a7e05130ed5cb9bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7e05130ed5cb9bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7e05130ed5cb9bd)]
    fn reference_a7e05130ed5cb9bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7e05130ed5cb9bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d06970aeac1bdb54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D06970AEAC1BDB54,
        GROUP_NAME,
        "count_javascript_semver_exclusivity_n_d06970aeac1bdb54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::space_run(args = (8usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::alternating(args = (10usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d06970aeac1bdb54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d06970aeac1bdb54)]
    fn native_d06970aeac1bdb54(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d06970aeac1bdb54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d06970aeac1bdb54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D06970AEAC1BDB54,
        GROUP_NAME,
        "count_rust_semver_exclusivity_n_d06970aeac1bdb54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d06970aeac1bdb54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d06970aeac1bdb54)]
    fn rust_d06970aeac1bdb54(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d06970aeac1bdb54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d06970aeac1bdb54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D06970AEAC1BDB54,
        GROUP_NAME,
        "count_rust_semver_exclusivity_n_d06970aeac1bdb54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d06970aeac1bdb54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d06970aeac1bdb54)]
    fn reference_d06970aeac1bdb54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d06970aeac1bdb54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de3f5d9fa6bdbb7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE3F5D9FA6BDBB7C,
        GROUP_NAME,
        "count_javascript_update_dependency_to_de3f5d9fa6bdbb7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de3f5d9fa6bdbb7c)]
    fn native_de3f5d9fa6bdbb7c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de3f5d9fa6bdbb7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de3f5d9fa6bdbb7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE3F5D9FA6BDBB7C,
        GROUP_NAME,
        "count_rust_update_dependency_to_de3f5d9fa6bdbb7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de3f5d9fa6bdbb7c)]
    fn rust_de3f5d9fa6bdbb7c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de3f5d9fa6bdbb7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de3f5d9fa6bdbb7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE3F5D9FA6BDBB7C,
        GROUP_NAME,
        "count_rust_update_dependency_to_de3f5d9fa6bdbb7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de3f5d9fa6bdbb7c)]
    fn reference_de3f5d9fa6bdbb7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de3f5d9fa6bdbb7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e80461c985f2859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E80461C985F2859,
        GROUP_NAME,
        "count_javascript_s_endif_0e80461c985f2859"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e80461c985f2859)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e80461c985f2859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e80461c985f2859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e80461c985f2859)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e80461c985f2859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e80461c985f2859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e80461c985f2859)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e80461c985f2859)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e80461c985f2859)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e80461c985f2859)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e80461c985f2859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e80461c985f2859)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e80461c985f2859)]
    fn native_0e80461c985f2859(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e80461c985f2859"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e80461c985f2859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E80461C985F2859,
        GROUP_NAME,
        "count_rust_s_endif_0e80461c985f2859"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e80461c985f2859)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e80461c985f2859)]
    fn rust_0e80461c985f2859(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e80461c985f2859"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e80461c985f2859(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E80461C985F2859,
        GROUP_NAME,
        "count_rust_s_endif_0e80461c985f2859"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e80461c985f2859)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e80461c985f2859)]
    fn reference_0e80461c985f2859(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e80461c985f2859"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1920aa0bcd1df048(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1920AA0BCD1DF048,
        GROUP_NAME,
        "count_javascript_three_webgpu_js_1920aa0bcd1df048"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::space_run(args = (8usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::alternating(args = (10usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1920aa0bcd1df048)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1920aa0bcd1df048)]
    fn native_1920aa0bcd1df048(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1920aa0bcd1df048"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1920aa0bcd1df048(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1920AA0BCD1DF048,
        GROUP_NAME,
        "count_rust_three_webgpu_js_1920aa0bcd1df048"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1920aa0bcd1df048)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1920aa0bcd1df048)]
    fn rust_1920aa0bcd1df048(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1920aa0bcd1df048"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1920aa0bcd1df048(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1920AA0BCD1DF048,
        GROUP_NAME,
        "count_rust_three_webgpu_js_1920aa0bcd1df048"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1920aa0bcd1df048)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1920aa0bcd1df048)]
    fn reference_1920aa0bcd1df048(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1920aa0bcd1df048"
        );
        std::hint::black_box(result)
    }
    fn setup_native_383cc2c07709aebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_383CC2C07709AEBB,
        GROUP_NAME,
        "count_javascript_s_383cc2c07709aebb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::space_run(args = (8usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::alternating(args = (10usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_383cc2c07709aebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_383cc2c07709aebb)]
    fn native_383cc2c07709aebb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_383cc2c07709aebb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_383cc2c07709aebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_383CC2C07709AEBB, GROUP_NAME, "count_rust_s_383cc2c07709aebb")]
    #[bench::empty(args = (0usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_383cc2c07709aebb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_383cc2c07709aebb)]
    fn rust_383cc2c07709aebb(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_383cc2c07709aebb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_383cc2c07709aebb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_383CC2C07709AEBB,
        GROUP_NAME,
        "count_rust_s_383cc2c07709aebb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_383cc2c07709aebb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_383cc2c07709aebb)]
    fn reference_383cc2c07709aebb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_383cc2c07709aebb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_45cd06bbd9871fca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_45CD06BBD9871FCA, GROUP_NAME, "count_rust_s_s_45cd06bbd9871fca")]
    #[bench::empty(args = (0usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_45cd06bbd9871fca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_45cd06bbd9871fca)]
    fn rust_45cd06bbd9871fca(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_45cd06bbd9871fca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45cd06bbd9871fca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45CD06BBD9871FCA,
        GROUP_NAME,
        "count_rust_s_s_45cd06bbd9871fca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45cd06bbd9871fca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45cd06bbd9871fca)]
    fn reference_45cd06bbd9871fca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45cd06bbd9871fca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fe4978f1661f8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FE4978F1661F8E3,
        GROUP_NAME,
        "count_javascript_url_4fe4978f1661f8e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fe4978f1661f8e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fe4978f1661f8e3)]
    fn native_4fe4978f1661f8e3(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fe4978f1661f8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fe4978f1661f8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4FE4978F1661F8E3, GROUP_NAME, "count_rust_url_4fe4978f1661f8e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fe4978f1661f8e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fe4978f1661f8e3)]
    fn rust_4fe4978f1661f8e3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fe4978f1661f8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fe4978f1661f8e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FE4978F1661F8E3,
        GROUP_NAME,
        "count_rust_url_4fe4978f1661f8e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fe4978f1661f8e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fe4978f1661f8e3)]
    fn reference_4fe4978f1661f8e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fe4978f1661f8e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a27aefa25fd8a3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A27AEFA25FD8A3BC,
        GROUP_NAME,
        "count_javascript_pattern_a27aefa25fd8a3bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a27aefa25fd8a3bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a27aefa25fd8a3bc)]
    fn native_a27aefa25fd8a3bc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a27aefa25fd8a3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a27aefa25fd8a3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A27AEFA25FD8A3BC,
        GROUP_NAME,
        "count_rust_pattern_a27aefa25fd8a3bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a27aefa25fd8a3bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a27aefa25fd8a3bc)]
    fn rust_a27aefa25fd8a3bc(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a27aefa25fd8a3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a27aefa25fd8a3bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A27AEFA25FD8A3BC,
        GROUP_NAME,
        "count_rust_pattern_a27aefa25fd8a3bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a27aefa25fd8a3bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a27aefa25fd8a3bc)]
    fn reference_a27aefa25fd8a3bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a27aefa25fd8a3bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad4ced12de5136c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD4CED12DE5136C2,
        GROUP_NAME,
        "count_javascript_identifier_has_already_been_ad4ced12de5136c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad4ced12de5136c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad4ced12de5136c2)]
    fn native_ad4ced12de5136c2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad4ced12de5136c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad4ced12de5136c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD4CED12DE5136C2,
        GROUP_NAME,
        "count_rust_identifier_has_already_been_ad4ced12de5136c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad4ced12de5136c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad4ced12de5136c2)]
    fn rust_ad4ced12de5136c2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad4ced12de5136c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad4ced12de5136c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD4CED12DE5136C2,
        GROUP_NAME,
        "count_rust_identifier_has_already_been_ad4ced12de5136c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad4ced12de5136c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad4ced12de5136c2)]
    fn reference_ad4ced12de5136c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad4ced12de5136c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ce9bcea018b1415b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CE9BCEA018B1415B,
        GROUP_NAME,
        "count_javascript_pattern_ce9bcea018b1415b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ce9bcea018b1415b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ce9bcea018b1415b)]
    fn native_ce9bcea018b1415b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ce9bcea018b1415b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ce9bcea018b1415b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CE9BCEA018B1415B,
        GROUP_NAME,
        "count_rust_pattern_ce9bcea018b1415b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ce9bcea018b1415b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ce9bcea018b1415b)]
    fn rust_ce9bcea018b1415b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ce9bcea018b1415b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ce9bcea018b1415b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CE9BCEA018B1415B,
        GROUP_NAME,
        "count_rust_pattern_ce9bcea018b1415b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ce9bcea018b1415b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ce9bcea018b1415b)]
    fn reference_ce9bcea018b1415b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ce9bcea018b1415b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fff5b2b59c51b815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFF5B2B59C51B815,
        GROUP_NAME,
        "count_javascript_w_rc_fff5b2b59c51b815"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::space_run(args = (8usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::alternating(args = (10usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fff5b2b59c51b815)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fff5b2b59c51b815)]
    fn native_fff5b2b59c51b815(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fff5b2b59c51b815"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fff5b2b59c51b815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFF5B2B59C51B815, GROUP_NAME, "count_rust_w_rc_fff5b2b59c51b815")]
    #[bench::empty(args = (0usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fff5b2b59c51b815)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fff5b2b59c51b815)]
    fn rust_fff5b2b59c51b815(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fff5b2b59c51b815"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fff5b2b59c51b815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFF5B2B59C51B815,
        GROUP_NAME,
        "count_rust_w_rc_fff5b2b59c51b815"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fff5b2b59c51b815)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fff5b2b59c51b815)]
    fn reference_fff5b2b59c51b815(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fff5b2b59c51b815"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50e86ddc94a63699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50E86DDC94A63699,
        GROUP_NAME,
        "count_javascript_style_s_s_s_50e86ddc94a63699"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::space_run(args = (8usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::alternating(args = (10usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50e86ddc94a63699)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50e86ddc94a63699)]
    fn native_50e86ddc94a63699(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50e86ddc94a63699"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50e86ddc94a63699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50E86DDC94A63699,
        GROUP_NAME,
        "count_rust_style_s_s_s_50e86ddc94a63699"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50e86ddc94a63699)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50e86ddc94a63699)]
    fn rust_50e86ddc94a63699(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50e86ddc94a63699"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50e86ddc94a63699(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50E86DDC94A63699,
        GROUP_NAME,
        "count_rust_style_s_s_s_50e86ddc94a63699"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50e86ddc94a63699)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50e86ddc94a63699)]
    fn reference_50e86ddc94a63699(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50e86ddc94a63699"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79eb06f899561cd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79EB06F899561CD1,
        GROUP_NAME,
        "count_javascript_data_79eb06f899561cd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79eb06f899561cd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79eb06f899561cd1)]
    fn native_79eb06f899561cd1(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79eb06f899561cd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79eb06f899561cd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79EB06F899561CD1, GROUP_NAME, "count_rust_data_79eb06f899561cd1")]
    #[bench::empty(args = (0usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79eb06f899561cd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79eb06f899561cd1)]
    fn rust_79eb06f899561cd1(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79eb06f899561cd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79eb06f899561cd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79EB06F899561CD1,
        GROUP_NAME,
        "count_rust_data_79eb06f899561cd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79eb06f899561cd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79eb06f899561cd1)]
    fn reference_79eb06f899561cd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79eb06f899561cd1"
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
                criterion::BenchmarkId::new(NATIVE_8054244D674110DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8054244d674110dc(regime);
                    bencher.iter(|| native_8054244d674110dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8054244D674110DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8054244d674110dc(regime);
                    bencher.iter(|| rust_8054244d674110dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8054244D674110DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8054244d674110dc(regime);
                    bencher.iter(|| reference_8054244d674110dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_975E433AEBCDBF44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_975e433aebcdbf44(regime);
                    bencher.iter(|| rust_975e433aebcdbf44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_975E433AEBCDBF44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_975e433aebcdbf44(regime);
                    bencher.iter(|| reference_975e433aebcdbf44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF3CBA967964C744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af3cba967964c744(regime);
                    bencher.iter(|| native_af3cba967964c744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF3CBA967964C744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af3cba967964c744(regime);
                    bencher.iter(|| rust_af3cba967964c744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF3CBA967964C744.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af3cba967964c744(regime);
                    bencher.iter(|| reference_af3cba967964c744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBF1E56FD1C937E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbf1e56fd1c937e3(regime);
                    bencher.iter(|| rust_bbf1e56fd1c937e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBF1E56FD1C937E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbf1e56fd1c937e3(regime);
                    bencher.iter(|| reference_bbf1e56fd1c937e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E526F632FD1CC8C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e526f632fd1cc8c1(regime);
                    bencher.iter(|| native_e526f632fd1cc8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E526F632FD1CC8C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e526f632fd1cc8c1(regime);
                    bencher.iter(|| rust_e526f632fd1cc8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E526F632FD1CC8C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e526f632fd1cc8c1(regime);
                    bencher.iter(|| reference_e526f632fd1cc8c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E692741EEF1F16DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e692741eef1f16dc(regime);
                    bencher.iter(|| native_e692741eef1f16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E692741EEF1F16DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e692741eef1f16dc(regime);
                    bencher.iter(|| rust_e692741eef1f16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E692741EEF1F16DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e692741eef1f16dc(regime);
                    bencher.iter(|| reference_e692741eef1f16dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28F86DB0463EC820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28f86db0463ec820(regime);
                    bencher.iter(|| native_28f86db0463ec820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28F86DB0463EC820.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28f86db0463ec820(regime);
                    bencher.iter(|| rust_28f86db0463ec820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F86DB0463EC820.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f86db0463ec820(regime);
                    bencher.iter(|| reference_28f86db0463ec820(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85D7AA3D8096C4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85d7aa3d8096c4a0(regime);
                    bencher.iter(|| native_85d7aa3d8096c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85D7AA3D8096C4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85d7aa3d8096c4a0(regime);
                    bencher.iter(|| rust_85d7aa3d8096c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85D7AA3D8096C4A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85d7aa3d8096c4a0(regime);
                    bencher.iter(|| reference_85d7aa3d8096c4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BABBCD0108944A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8babbcd0108944a7(regime);
                    bencher.iter(|| native_8babbcd0108944a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BABBCD0108944A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8babbcd0108944a7(regime);
                    bencher.iter(|| rust_8babbcd0108944a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BABBCD0108944A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8babbcd0108944a7(regime);
                    bencher.iter(|| reference_8babbcd0108944a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D3A9370116B9ECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d3a9370116b9ece(regime);
                    bencher.iter(|| native_9d3a9370116b9ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D3A9370116B9ECE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d3a9370116b9ece(regime);
                    bencher.iter(|| rust_9d3a9370116b9ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D3A9370116B9ECE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d3a9370116b9ece(regime);
                    bencher.iter(|| reference_9d3a9370116b9ece(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E94C1A85FE66EB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e94c1a85fe66eb9b(regime);
                    bencher.iter(|| native_e94c1a85fe66eb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E94C1A85FE66EB9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e94c1a85fe66eb9b(regime);
                    bencher.iter(|| rust_e94c1a85fe66eb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E94C1A85FE66EB9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e94c1a85fe66eb9b(regime);
                    bencher.iter(|| reference_e94c1a85fe66eb9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF9B9431AF42DFF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef9b9431af42dff8(regime);
                    bencher.iter(|| native_ef9b9431af42dff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF9B9431AF42DFF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef9b9431af42dff8(regime);
                    bencher.iter(|| rust_ef9b9431af42dff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF9B9431AF42DFF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef9b9431af42dff8(regime);
                    bencher.iter(|| reference_ef9b9431af42dff8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2A2A6BB01777282.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2a2a6bb01777282(regime);
                    bencher.iter(|| native_c2a2a6bb01777282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2A2A6BB01777282.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2a2a6bb01777282(regime);
                    bencher.iter(|| rust_c2a2a6bb01777282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2A2A6BB01777282.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2a2a6bb01777282(regime);
                    bencher.iter(|| reference_c2a2a6bb01777282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24CC64191F7D5C56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24cc64191f7d5c56(regime);
                    bencher.iter(|| native_24cc64191f7d5c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24CC64191F7D5C56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24cc64191f7d5c56(regime);
                    bencher.iter(|| rust_24cc64191f7d5c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24CC64191F7D5C56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24cc64191f7d5c56(regime);
                    bencher.iter(|| reference_24cc64191f7d5c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2626C752B73F8334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2626c752b73f8334(regime);
                    bencher.iter(|| native_2626c752b73f8334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2626C752B73F8334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2626c752b73f8334(regime);
                    bencher.iter(|| rust_2626c752b73f8334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2626C752B73F8334.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2626c752b73f8334(regime);
                    bencher.iter(|| reference_2626c752b73f8334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_285D25F08CF53D82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_285d25f08cf53d82(regime);
                    bencher.iter(|| native_285d25f08cf53d82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_285D25F08CF53D82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_285d25f08cf53d82(regime);
                    bencher.iter(|| rust_285d25f08cf53d82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_285D25F08CF53D82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_285d25f08cf53d82(regime);
                    bencher.iter(|| reference_285d25f08cf53d82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67E7F3FE3D78166C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67e7f3fe3d78166c(regime);
                    bencher.iter(|| native_67e7f3fe3d78166c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67E7F3FE3D78166C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67e7f3fe3d78166c(regime);
                    bencher.iter(|| rust_67e7f3fe3d78166c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67E7F3FE3D78166C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67e7f3fe3d78166c(regime);
                    bencher.iter(|| reference_67e7f3fe3d78166c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6BECEFEBDA7165A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6becefebda7165a(regime);
                    bencher.iter(|| native_a6becefebda7165a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6BECEFEBDA7165A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6becefebda7165a(regime);
                    bencher.iter(|| rust_a6becefebda7165a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6BECEFEBDA7165A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6becefebda7165a(regime);
                    bencher.iter(|| reference_a6becefebda7165a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7E05130ED5CB9BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7e05130ed5cb9bd(regime);
                    bencher.iter(|| rust_a7e05130ed5cb9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7E05130ED5CB9BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7e05130ed5cb9bd(regime);
                    bencher.iter(|| reference_a7e05130ed5cb9bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D06970AEAC1BDB54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d06970aeac1bdb54(regime);
                    bencher.iter(|| native_d06970aeac1bdb54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D06970AEAC1BDB54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d06970aeac1bdb54(regime);
                    bencher.iter(|| rust_d06970aeac1bdb54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D06970AEAC1BDB54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d06970aeac1bdb54(regime);
                    bencher.iter(|| reference_d06970aeac1bdb54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE3F5D9FA6BDBB7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de3f5d9fa6bdbb7c(regime);
                    bencher.iter(|| native_de3f5d9fa6bdbb7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE3F5D9FA6BDBB7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de3f5d9fa6bdbb7c(regime);
                    bencher.iter(|| rust_de3f5d9fa6bdbb7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE3F5D9FA6BDBB7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de3f5d9fa6bdbb7c(regime);
                    bencher.iter(|| reference_de3f5d9fa6bdbb7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E80461C985F2859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e80461c985f2859(regime);
                    bencher.iter(|| native_0e80461c985f2859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E80461C985F2859.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e80461c985f2859(regime);
                    bencher.iter(|| rust_0e80461c985f2859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E80461C985F2859.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e80461c985f2859(regime);
                    bencher.iter(|| reference_0e80461c985f2859(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1920AA0BCD1DF048.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1920aa0bcd1df048(regime);
                    bencher.iter(|| native_1920aa0bcd1df048(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1920AA0BCD1DF048.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1920aa0bcd1df048(regime);
                    bencher.iter(|| rust_1920aa0bcd1df048(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1920AA0BCD1DF048.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1920aa0bcd1df048(regime);
                    bencher.iter(|| reference_1920aa0bcd1df048(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_383CC2C07709AEBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_383cc2c07709aebb(regime);
                    bencher.iter(|| native_383cc2c07709aebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_383CC2C07709AEBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_383cc2c07709aebb(regime);
                    bencher.iter(|| rust_383cc2c07709aebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_383CC2C07709AEBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_383cc2c07709aebb(regime);
                    bencher.iter(|| reference_383cc2c07709aebb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_45CD06BBD9871FCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_45cd06bbd9871fca(regime);
                    bencher.iter(|| rust_45cd06bbd9871fca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45CD06BBD9871FCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45cd06bbd9871fca(regime);
                    bencher.iter(|| reference_45cd06bbd9871fca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FE4978F1661F8E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fe4978f1661f8e3(regime);
                    bencher.iter(|| native_4fe4978f1661f8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FE4978F1661F8E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fe4978f1661f8e3(regime);
                    bencher.iter(|| rust_4fe4978f1661f8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FE4978F1661F8E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fe4978f1661f8e3(regime);
                    bencher.iter(|| reference_4fe4978f1661f8e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A27AEFA25FD8A3BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a27aefa25fd8a3bc(regime);
                    bencher.iter(|| native_a27aefa25fd8a3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A27AEFA25FD8A3BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a27aefa25fd8a3bc(regime);
                    bencher.iter(|| rust_a27aefa25fd8a3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A27AEFA25FD8A3BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a27aefa25fd8a3bc(regime);
                    bencher.iter(|| reference_a27aefa25fd8a3bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD4CED12DE5136C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad4ced12de5136c2(regime);
                    bencher.iter(|| native_ad4ced12de5136c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD4CED12DE5136C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad4ced12de5136c2(regime);
                    bencher.iter(|| rust_ad4ced12de5136c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD4CED12DE5136C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad4ced12de5136c2(regime);
                    bencher.iter(|| reference_ad4ced12de5136c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CE9BCEA018B1415B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ce9bcea018b1415b(regime);
                    bencher.iter(|| native_ce9bcea018b1415b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CE9BCEA018B1415B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ce9bcea018b1415b(regime);
                    bencher.iter(|| rust_ce9bcea018b1415b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CE9BCEA018B1415B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ce9bcea018b1415b(regime);
                    bencher.iter(|| reference_ce9bcea018b1415b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFF5B2B59C51B815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fff5b2b59c51b815(regime);
                    bencher.iter(|| native_fff5b2b59c51b815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFF5B2B59C51B815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fff5b2b59c51b815(regime);
                    bencher.iter(|| rust_fff5b2b59c51b815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFF5B2B59C51B815.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fff5b2b59c51b815(regime);
                    bencher.iter(|| reference_fff5b2b59c51b815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50E86DDC94A63699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50e86ddc94a63699(regime);
                    bencher.iter(|| native_50e86ddc94a63699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50E86DDC94A63699.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50e86ddc94a63699(regime);
                    bencher.iter(|| rust_50e86ddc94a63699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50E86DDC94A63699.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50e86ddc94a63699(regime);
                    bencher.iter(|| reference_50e86ddc94a63699(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79EB06F899561CD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79eb06f899561cd1(regime);
                    bencher.iter(|| native_79eb06f899561cd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79EB06F899561CD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79eb06f899561cd1(regime);
                    bencher.iter(|| rust_79eb06f899561cd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79EB06F899561CD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79eb06f899561cd1(regime);
                    bencher.iter(|| reference_79eb06f899561cd1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8054244D674110DC , RUST_8054244D674110DC , REFERENCE_8054244D674110DC , RUST_975E433AEBCDBF44 , REFERENCE_975E433AEBCDBF44 , NATIVE_AF3CBA967964C744 , RUST_AF3CBA967964C744 , REFERENCE_AF3CBA967964C744 , RUST_BBF1E56FD1C937E3 , REFERENCE_BBF1E56FD1C937E3 , NATIVE_E526F632FD1CC8C1 , RUST_E526F632FD1CC8C1 , REFERENCE_E526F632FD1CC8C1 , NATIVE_E692741EEF1F16DC , RUST_E692741EEF1F16DC , REFERENCE_E692741EEF1F16DC , NATIVE_28F86DB0463EC820 , RUST_28F86DB0463EC820 , REFERENCE_28F86DB0463EC820 , NATIVE_85D7AA3D8096C4A0 , RUST_85D7AA3D8096C4A0 , REFERENCE_85D7AA3D8096C4A0 , NATIVE_8BABBCD0108944A7 , RUST_8BABBCD0108944A7 , REFERENCE_8BABBCD0108944A7 , NATIVE_9D3A9370116B9ECE , RUST_9D3A9370116B9ECE , REFERENCE_9D3A9370116B9ECE , NATIVE_E94C1A85FE66EB9B , RUST_E94C1A85FE66EB9B , REFERENCE_E94C1A85FE66EB9B , NATIVE_EF9B9431AF42DFF8 , RUST_EF9B9431AF42DFF8 , REFERENCE_EF9B9431AF42DFF8 , NATIVE_C2A2A6BB01777282 , RUST_C2A2A6BB01777282 , REFERENCE_C2A2A6BB01777282 , NATIVE_24CC64191F7D5C56 , RUST_24CC64191F7D5C56 , REFERENCE_24CC64191F7D5C56 , NATIVE_2626C752B73F8334 , RUST_2626C752B73F8334 , REFERENCE_2626C752B73F8334 , NATIVE_285D25F08CF53D82 , RUST_285D25F08CF53D82 , REFERENCE_285D25F08CF53D82 , NATIVE_67E7F3FE3D78166C , RUST_67E7F3FE3D78166C , REFERENCE_67E7F3FE3D78166C , NATIVE_A6BECEFEBDA7165A , RUST_A6BECEFEBDA7165A , REFERENCE_A6BECEFEBDA7165A , RUST_A7E05130ED5CB9BD , REFERENCE_A7E05130ED5CB9BD , NATIVE_D06970AEAC1BDB54 , RUST_D06970AEAC1BDB54 , REFERENCE_D06970AEAC1BDB54 , NATIVE_DE3F5D9FA6BDBB7C , RUST_DE3F5D9FA6BDBB7C , REFERENCE_DE3F5D9FA6BDBB7C , NATIVE_0E80461C985F2859 , RUST_0E80461C985F2859 , REFERENCE_0E80461C985F2859 , NATIVE_1920AA0BCD1DF048 , RUST_1920AA0BCD1DF048 , REFERENCE_1920AA0BCD1DF048 , NATIVE_383CC2C07709AEBB , RUST_383CC2C07709AEBB , REFERENCE_383CC2C07709AEBB , RUST_45CD06BBD9871FCA , REFERENCE_45CD06BBD9871FCA , NATIVE_4FE4978F1661F8E3 , RUST_4FE4978F1661F8E3 , REFERENCE_4FE4978F1661F8E3 , NATIVE_A27AEFA25FD8A3BC , RUST_A27AEFA25FD8A3BC , REFERENCE_A27AEFA25FD8A3BC , NATIVE_AD4CED12DE5136C2 , RUST_AD4CED12DE5136C2 , REFERENCE_AD4CED12DE5136C2 , NATIVE_CE9BCEA018B1415B , RUST_CE9BCEA018B1415B , REFERENCE_CE9BCEA018B1415B , NATIVE_FFF5B2B59C51B815 , RUST_FFF5B2B59C51B815 , REFERENCE_FFF5B2B59C51B815 , NATIVE_50E86DDC94A63699 , RUST_50E86DDC94A63699 , REFERENCE_50E86DDC94A63699 , NATIVE_79EB06F899561CD1 , RUST_79EB06F899561CD1 , REFERENCE_79EB06F899561CD1] , } , } ,);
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
