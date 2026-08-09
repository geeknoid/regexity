//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_class_ascii_002";
regexity::regex!(Native0, "[/\\\\]", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[/\\\\]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[\\t\\n\\r]", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[\\t\\n\\r]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[\\\\/]", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[\\\\/]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[&|<>^%\\r\\n]", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[&|<>^%\\r\\n]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\\\']", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\\\']", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[&\"']", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[&\"']", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[&\"<]", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[&\"<]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "r|s", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "r|s", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[A-Za-z_]", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[A-Za-z_]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\\r\\n]", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\\r\\n]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[ \\t]", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[ \\t]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[0-9.]", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[0-9.]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[/|\\\\]", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[/|\\\\]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[/\\\\:*?\"<>|\\x00-\\x1F\\x7F]",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[/\\\\:*?\"<>|\\x00-\\x1F\\x7F]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\"\\\\]", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\"\\\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[a-zA-Z0-9_-]", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[a-zA-Z0-9_-]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\t|;", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\t|;", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\t| ", dialect = JavaScript);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\t| ", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[A-Za-z]", dialect = JavaScript);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[A-Za-z]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\/|\\\\", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\/|\\\\", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\n'\\\\]", dialect = JavaScript);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\n'\\\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[\\t\\n\\f\\r\\x0B]", dialect = JavaScript);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[\\t\\n\\f\\r\\x0B]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[*/]", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[*/]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[*{]", dialect = JavaScript);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[*{]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[<>&]", dialect = JavaScript);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[<>&]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[+~]", dialect = JavaScript);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[+~]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[*?{}\\\\]", dialect = JavaScript);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[*?{}\\\\]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[\\t\\n\\f\\r ]", dialect = JavaScript);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[\\t\\n\\f\\r ]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[&\"'<>]", dialect = JavaScript);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[&\"'<>]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[\\n\\r]", dialect = JavaScript);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[\\n\\r]", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[()]", dialect = JavaScript);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[()]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[\\n\"\\\\]", dialect = JavaScript);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[\\n\"\\\\]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5472usize,
        id: "7b0025811bed76f6",
        pattern: "[/\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmpack/lib/index.js",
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
        index: 5760usize,
        id: "7c53804282bc4381",
        pattern: "[\\t\\n\\r]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/normalizeURLForProtocolCheck.js",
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
        index: 5658usize,
        id: "7f1c140c38f93646",
        pattern: "[\\\\/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/dashboard/src/debuggerPanel.tsx",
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
        index: 5369usize,
        id: "7f21e62a1e9bd40a",
        pattern: "[&|<>^%\\r\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/.github/scripts/measure-command.mjs",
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
        index: 5649usize,
        id: "7f37d40c3911443e",
        pattern: "[\\\\']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/json/JsonGenerator.js",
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
        index: 5358usize,
        id: "8894cdb99566bf46",
        pattern: "[&\"']",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/HtmlInlineHtmlDependency.js",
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
        index: 5360usize,
        id: "88e9cdb995aeff45",
        pattern: "[&\"<]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/escaping.js",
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
        index: 13715usize,
        id: "89d1bd1960e02e88",
        pattern: "r|s",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/tsl/TSLCore.js",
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
        index: 5598usize,
        id: "8cd5fd6a32625b86",
        pattern: "[A-Za-z_]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/3-transform/server/visitors/AssignmentExpression.js",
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
        index: 5714usize,
        id: "952c5f47cb789409",
        pattern: "[\\r\\n]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/helpers/formDataToStream.js",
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
        index: 5305usize,
        id: "993293aac988afe1",
        pattern: "[ \\t]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/acorn.js",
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
        index: 5481usize,
        id: "99e220054f2eee05",
        pattern: "[0-9.]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/object/property-path/src/token/NumericLiteral.ts",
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
        index: 5480usize,
        id: "9b05626ac8ae57bc",
        pattern: "[/|\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/telemetry/src/project-info.ts",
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
        index: 5469usize,
        id: "9b88cf4a31052f08",
        pattern: "[/\\\\:*?\"<>|\\x00-\\x1F\\x7F]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/compliance/commands/src/sbom/sbom.ts",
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
        index: 5339usize,
        id: "9fb42b9a455b4fc7",
        pattern: "[\"\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/stringUtils.ts",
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
        index: 6165usize,
        id: "a0166033a3921817",
        pattern: "[a-zA-Z0-9_-]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/read/style.js",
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
        index: 8377usize,
        id: "a3e9723d8453fe38",
        pattern: "\\t|;",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/utils/LoopNode.js",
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
        index: 8376usize,
        id: "a3e97d3d845410e9",
        pattern: "\\t| ",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-interactive-tools/sources/commands/search.tsx",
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
        index: 5586usize,
        id: "a45834f8014afaa5",
        pattern: "[A-Za-z]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright-core/src/tools/cli-client/minimist.ts",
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
        index: 6906usize,
        id: "a5662e9987b218f8",
        pattern: "\\/|\\\\",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Compiler.js",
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
        index: 5683usize,
        id: "a93031a9dabfe5fc",
        pattern: "[\\n'\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssUrlDependency.js",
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
        index: 5754usize,
        id: "a9d247494524977d",
        pattern: "[\\t\\n\\f\\r\\x0B]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro/src/transitions/cssesc.ts",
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
        index: 5401usize,
        id: "aa7bd46602f4ab70",
        pattern: "[*/]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/ast/nodes/Program.ts",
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
        index: 5405usize,
        id: "ab10d4660372cf64",
        pattern: "[*{]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/compile.ts",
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
        index: 5538usize,
        id: "aee621034033c921",
        pattern: "[<>&]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/expressjs/express/blob/023767fe9872e029271df1418f73401bff20ff40/lib/response.js",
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
        index: 5416usize,
        id: "b27141660743bdce",
        pattern: "[+~]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jquery/jquery/blob/71c0dd14927c41d1aab5ce5ef2687d7808a4186b/src/selector/var/rsibling.js",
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
        index: 5403usize,
        id: "b4af724be3169f80",
        pattern: "[*?{}\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/isomorphic/urlMatch.ts",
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
        index: 5750usize,
        id: "b86a88a0b021692f",
        pattern: "[\\t\\n\\f\\r ]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-runtime/src/internals/dataUri.ts",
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
        index: 5357usize,
        id: "b9c4530129ac8188",
        pattern: "[&\"'<>]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/reporters/junit.ts",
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
        index: 5686usize,
        id: "b9d7603074de9a19",
        pattern: "[\\n\\r]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/expect-utils/src/utils.ts",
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
        index: 5392usize,
        id: "bae066660bf9b210",
        pattern: "[()]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/language-markdown/print/mdast.js",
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
        index: 5682usize,
        id: "bea947c0b79d26bd",
        pattern: "[\\n\"\\\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/dependencies/CssUrlDependency.js",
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
    fn setup_rust_7b0025811bed76f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B0025811BED76F6,
        GROUP_NAME,
        "count_rust_pattern_7b0025811bed76f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b0025811bed76f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b0025811bed76f6)]
    fn rust_7b0025811bed76f6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b0025811bed76f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b0025811bed76f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B0025811BED76F6,
        GROUP_NAME,
        "count_rust_pattern_7b0025811bed76f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b0025811bed76f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b0025811bed76f6)]
    fn reference_7b0025811bed76f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b0025811bed76f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c53804282bc4381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7C53804282BC4381, GROUP_NAME, "count_rust_t_n_r_7c53804282bc4381")]
    #[bench::empty(args = (0usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c53804282bc4381)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c53804282bc4381)]
    fn rust_7c53804282bc4381(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c53804282bc4381"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c53804282bc4381(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C53804282BC4381,
        GROUP_NAME,
        "count_rust_t_n_r_7c53804282bc4381"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c53804282bc4381)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c53804282bc4381)]
    fn reference_7c53804282bc4381(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c53804282bc4381"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f1c140c38f93646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F1C140C38F93646,
        GROUP_NAME,
        "count_rust_pattern_7f1c140c38f93646"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f1c140c38f93646)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f1c140c38f93646)]
    fn rust_7f1c140c38f93646(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f1c140c38f93646"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f1c140c38f93646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F1C140C38F93646,
        GROUP_NAME,
        "count_rust_pattern_7f1c140c38f93646"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f1c140c38f93646)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f1c140c38f93646)]
    fn reference_7f1c140c38f93646(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f1c140c38f93646"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f21e62a1e9bd40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F21E62A1E9BD40A, GROUP_NAME, "count_rust_r_n_7f21e62a1e9bd40a")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f21e62a1e9bd40a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f21e62a1e9bd40a)]
    fn rust_7f21e62a1e9bd40a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f21e62a1e9bd40a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f21e62a1e9bd40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F21E62A1E9BD40A,
        GROUP_NAME,
        "count_rust_r_n_7f21e62a1e9bd40a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f21e62a1e9bd40a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f21e62a1e9bd40a)]
    fn reference_7f21e62a1e9bd40a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f21e62a1e9bd40a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f37d40c3911443e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F37D40C3911443E,
        GROUP_NAME,
        "count_rust_pattern_7f37d40c3911443e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f37d40c3911443e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f37d40c3911443e)]
    fn rust_7f37d40c3911443e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f37d40c3911443e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f37d40c3911443e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F37D40C3911443E,
        GROUP_NAME,
        "count_rust_pattern_7f37d40c3911443e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f37d40c3911443e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f37d40c3911443e)]
    fn reference_7f37d40c3911443e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f37d40c3911443e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8894cdb99566bf46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8894CDB99566BF46,
        GROUP_NAME,
        "count_rust_pattern_8894cdb99566bf46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8894cdb99566bf46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8894cdb99566bf46)]
    fn rust_8894cdb99566bf46(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8894cdb99566bf46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8894cdb99566bf46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8894CDB99566BF46,
        GROUP_NAME,
        "count_rust_pattern_8894cdb99566bf46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8894cdb99566bf46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8894cdb99566bf46)]
    fn reference_8894cdb99566bf46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8894cdb99566bf46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88e9cdb995aeff45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88E9CDB995AEFF45,
        GROUP_NAME,
        "count_rust_pattern_88e9cdb995aeff45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88e9cdb995aeff45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88e9cdb995aeff45)]
    fn rust_88e9cdb995aeff45(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88e9cdb995aeff45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88e9cdb995aeff45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88E9CDB995AEFF45,
        GROUP_NAME,
        "count_rust_pattern_88e9cdb995aeff45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88e9cdb995aeff45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88e9cdb995aeff45)]
    fn reference_88e9cdb995aeff45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88e9cdb995aeff45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89d1bd1960e02e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_89D1BD1960E02E88, GROUP_NAME, "count_rust_r_s_89d1bd1960e02e88")]
    #[bench::empty(args = (0usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89d1bd1960e02e88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89d1bd1960e02e88)]
    fn rust_89d1bd1960e02e88(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89d1bd1960e02e88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89d1bd1960e02e88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89D1BD1960E02E88,
        GROUP_NAME,
        "count_rust_r_s_89d1bd1960e02e88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89d1bd1960e02e88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89d1bd1960e02e88)]
    fn reference_89d1bd1960e02e88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89d1bd1960e02e88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cd5fd6a32625b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CD5FD6A32625B86,
        GROUP_NAME,
        "count_rust_a_za_z_8cd5fd6a32625b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cd5fd6a32625b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cd5fd6a32625b86)]
    fn rust_8cd5fd6a32625b86(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cd5fd6a32625b86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cd5fd6a32625b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CD5FD6A32625B86,
        GROUP_NAME,
        "count_rust_a_za_z_8cd5fd6a32625b86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cd5fd6a32625b86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cd5fd6a32625b86)]
    fn reference_8cd5fd6a32625b86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cd5fd6a32625b86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_952c5f47cb789409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_952C5F47CB789409, GROUP_NAME, "count_rust_r_n_952c5f47cb789409")]
    #[bench::empty(args = (0usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::space_run(args = (8usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::alternating(args = (10usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_952c5f47cb789409)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_952c5f47cb789409)]
    fn rust_952c5f47cb789409(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_952c5f47cb789409"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_952c5f47cb789409(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_952C5F47CB789409,
        GROUP_NAME,
        "count_rust_r_n_952c5f47cb789409"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_952c5f47cb789409)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_952c5f47cb789409)]
    fn reference_952c5f47cb789409(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_952c5f47cb789409"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_993293aac988afe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_993293AAC988AFE1, GROUP_NAME, "count_rust_t_993293aac988afe1")]
    #[bench::empty(args = (0usize), setup = setup_rust_993293aac988afe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_993293aac988afe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_993293aac988afe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_993293aac988afe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_993293aac988afe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_993293aac988afe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_993293aac988afe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_993293aac988afe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_993293aac988afe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_993293aac988afe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_993293aac988afe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_993293aac988afe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_993293aac988afe1)]
    fn rust_993293aac988afe1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_993293aac988afe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_993293aac988afe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_993293AAC988AFE1,
        GROUP_NAME,
        "count_rust_t_993293aac988afe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_993293aac988afe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_993293aac988afe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_993293aac988afe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_993293aac988afe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_993293aac988afe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_993293aac988afe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_993293aac988afe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_993293aac988afe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_993293aac988afe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_993293aac988afe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_993293aac988afe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_993293aac988afe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_993293aac988afe1)]
    fn reference_993293aac988afe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_993293aac988afe1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99e220054f2eee05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_99E220054F2EEE05, GROUP_NAME, "count_rust_0_9_99e220054f2eee05")]
    #[bench::empty(args = (0usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99e220054f2eee05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99e220054f2eee05)]
    fn rust_99e220054f2eee05(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99e220054f2eee05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99e220054f2eee05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99E220054F2EEE05,
        GROUP_NAME,
        "count_rust_0_9_99e220054f2eee05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99e220054f2eee05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99e220054f2eee05)]
    fn reference_99e220054f2eee05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99e220054f2eee05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b05626ac8ae57bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B05626AC8AE57BC,
        GROUP_NAME,
        "count_rust_pattern_9b05626ac8ae57bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b05626ac8ae57bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b05626ac8ae57bc)]
    fn rust_9b05626ac8ae57bc(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b05626ac8ae57bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b05626ac8ae57bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B05626AC8AE57BC,
        GROUP_NAME,
        "count_rust_pattern_9b05626ac8ae57bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b05626ac8ae57bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b05626ac8ae57bc)]
    fn reference_9b05626ac8ae57bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b05626ac8ae57bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b88cf4a31052f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B88CF4A31052F08,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_9b88cf4a31052f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b88cf4a31052f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b88cf4a31052f08)]
    fn rust_9b88cf4a31052f08(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b88cf4a31052f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b88cf4a31052f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B88CF4A31052F08,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_9b88cf4a31052f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b88cf4a31052f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b88cf4a31052f08)]
    fn reference_9b88cf4a31052f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b88cf4a31052f08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fb42b9a455b4fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FB42B9A455B4FC7,
        GROUP_NAME,
        "count_rust_pattern_9fb42b9a455b4fc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fb42b9a455b4fc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fb42b9a455b4fc7)]
    fn rust_9fb42b9a455b4fc7(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fb42b9a455b4fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb42b9a455b4fc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB42B9A455B4FC7,
        GROUP_NAME,
        "count_rust_pattern_9fb42b9a455b4fc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb42b9a455b4fc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb42b9a455b4fc7)]
    fn reference_9fb42b9a455b4fc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb42b9a455b4fc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0166033a3921817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0166033A3921817,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a0166033a3921817"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0166033a3921817)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0166033a3921817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0166033a3921817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0166033a3921817)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0166033a3921817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0166033a3921817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0166033a3921817)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0166033a3921817)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0166033a3921817)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0166033a3921817)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0166033a3921817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0166033a3921817)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0166033a3921817)]
    fn rust_a0166033a3921817(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0166033a3921817"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0166033a3921817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0166033A3921817,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a0166033a3921817"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0166033a3921817)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0166033a3921817)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0166033a3921817)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0166033a3921817)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0166033a3921817)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0166033a3921817)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0166033a3921817)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0166033a3921817)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0166033a3921817)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0166033a3921817)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0166033a3921817)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0166033a3921817)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0166033a3921817)]
    fn reference_a0166033a3921817(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0166033a3921817"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3e9723d8453fe38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A3E9723D8453FE38, GROUP_NAME, "count_rust_t_a3e9723d8453fe38")]
    #[bench::empty(args = (0usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3e9723d8453fe38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3e9723d8453fe38)]
    fn rust_a3e9723d8453fe38(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3e9723d8453fe38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3e9723d8453fe38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3E9723D8453FE38,
        GROUP_NAME,
        "count_rust_t_a3e9723d8453fe38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3e9723d8453fe38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3e9723d8453fe38)]
    fn reference_a3e9723d8453fe38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3e9723d8453fe38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3e97d3d845410e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A3E97D3D845410E9, GROUP_NAME, "count_rust_t_a3e97d3d845410e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3e97d3d845410e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3e97d3d845410e9)]
    fn rust_a3e97d3d845410e9(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3e97d3d845410e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3e97d3d845410e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3E97D3D845410E9,
        GROUP_NAME,
        "count_rust_t_a3e97d3d845410e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3e97d3d845410e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3e97d3d845410e9)]
    fn reference_a3e97d3d845410e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3e97d3d845410e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a45834f8014afaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A45834F8014AFAA5,
        GROUP_NAME,
        "count_rust_a_za_z_a45834f8014afaa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a45834f8014afaa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a45834f8014afaa5)]
    fn rust_a45834f8014afaa5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a45834f8014afaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a45834f8014afaa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A45834F8014AFAA5,
        GROUP_NAME,
        "count_rust_a_za_z_a45834f8014afaa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a45834f8014afaa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a45834f8014afaa5)]
    fn reference_a45834f8014afaa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a45834f8014afaa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5662e9987b218f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5662E9987B218F8,
        GROUP_NAME,
        "count_rust_pattern_a5662e9987b218f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5662e9987b218f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5662e9987b218f8)]
    fn rust_a5662e9987b218f8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5662e9987b218f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5662e9987b218f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5662E9987B218F8,
        GROUP_NAME,
        "count_rust_pattern_a5662e9987b218f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5662e9987b218f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5662e9987b218f8)]
    fn reference_a5662e9987b218f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5662e9987b218f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a93031a9dabfe5fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A93031A9DABFE5FC, GROUP_NAME, "count_rust_n_a93031a9dabfe5fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a93031a9dabfe5fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a93031a9dabfe5fc)]
    fn rust_a93031a9dabfe5fc(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a93031a9dabfe5fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a93031a9dabfe5fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A93031A9DABFE5FC,
        GROUP_NAME,
        "count_rust_n_a93031a9dabfe5fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a93031a9dabfe5fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a93031a9dabfe5fc)]
    fn reference_a93031a9dabfe5fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a93031a9dabfe5fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9d247494524977d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9D247494524977D,
        GROUP_NAME,
        "count_rust_t_n_f_r_a9d247494524977d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9d247494524977d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9d247494524977d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9d247494524977d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9d247494524977d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9d247494524977d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9d247494524977d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9d247494524977d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9d247494524977d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9d247494524977d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9d247494524977d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9d247494524977d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9d247494524977d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9d247494524977d)]
    fn rust_a9d247494524977d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9d247494524977d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9d247494524977d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9D247494524977D,
        GROUP_NAME,
        "count_rust_t_n_f_r_a9d247494524977d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9d247494524977d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9d247494524977d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9d247494524977d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9d247494524977d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9d247494524977d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9d247494524977d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9d247494524977d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9d247494524977d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9d247494524977d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9d247494524977d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9d247494524977d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9d247494524977d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9d247494524977d)]
    fn reference_a9d247494524977d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9d247494524977d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa7bd46602f4ab70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA7BD46602F4AB70,
        GROUP_NAME,
        "count_rust_pattern_aa7bd46602f4ab70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa7bd46602f4ab70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa7bd46602f4ab70)]
    fn rust_aa7bd46602f4ab70(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa7bd46602f4ab70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa7bd46602f4ab70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA7BD46602F4AB70,
        GROUP_NAME,
        "count_rust_pattern_aa7bd46602f4ab70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa7bd46602f4ab70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa7bd46602f4ab70)]
    fn reference_aa7bd46602f4ab70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa7bd46602f4ab70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab10d4660372cf64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB10D4660372CF64,
        GROUP_NAME,
        "count_rust_pattern_ab10d4660372cf64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab10d4660372cf64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab10d4660372cf64)]
    fn rust_ab10d4660372cf64(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab10d4660372cf64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab10d4660372cf64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB10D4660372CF64,
        GROUP_NAME,
        "count_rust_pattern_ab10d4660372cf64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab10d4660372cf64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab10d4660372cf64)]
    fn reference_ab10d4660372cf64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab10d4660372cf64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aee621034033c921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AEE621034033C921,
        GROUP_NAME,
        "count_rust_pattern_aee621034033c921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aee621034033c921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aee621034033c921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aee621034033c921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aee621034033c921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aee621034033c921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aee621034033c921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aee621034033c921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aee621034033c921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aee621034033c921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aee621034033c921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aee621034033c921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aee621034033c921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aee621034033c921)]
    fn rust_aee621034033c921(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aee621034033c921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aee621034033c921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEE621034033C921,
        GROUP_NAME,
        "count_rust_pattern_aee621034033c921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aee621034033c921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aee621034033c921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aee621034033c921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aee621034033c921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aee621034033c921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aee621034033c921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aee621034033c921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aee621034033c921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aee621034033c921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aee621034033c921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aee621034033c921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aee621034033c921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aee621034033c921)]
    fn reference_aee621034033c921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aee621034033c921"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b27141660743bdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B27141660743BDCE,
        GROUP_NAME,
        "count_rust_pattern_b27141660743bdce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b27141660743bdce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b27141660743bdce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b27141660743bdce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b27141660743bdce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b27141660743bdce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b27141660743bdce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b27141660743bdce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b27141660743bdce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b27141660743bdce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b27141660743bdce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b27141660743bdce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b27141660743bdce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b27141660743bdce)]
    fn rust_b27141660743bdce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b27141660743bdce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b27141660743bdce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B27141660743BDCE,
        GROUP_NAME,
        "count_rust_pattern_b27141660743bdce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b27141660743bdce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b27141660743bdce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b27141660743bdce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b27141660743bdce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b27141660743bdce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b27141660743bdce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b27141660743bdce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b27141660743bdce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b27141660743bdce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b27141660743bdce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b27141660743bdce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b27141660743bdce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b27141660743bdce)]
    fn reference_b27141660743bdce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b27141660743bdce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4af724be3169f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4AF724BE3169F80,
        GROUP_NAME,
        "count_rust_pattern_b4af724be3169f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4af724be3169f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4af724be3169f80)]
    fn rust_b4af724be3169f80(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4af724be3169f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4af724be3169f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4AF724BE3169F80,
        GROUP_NAME,
        "count_rust_pattern_b4af724be3169f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4af724be3169f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4af724be3169f80)]
    fn reference_b4af724be3169f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4af724be3169f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b86a88a0b021692f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B86A88A0B021692F,
        GROUP_NAME,
        "count_rust_t_n_f_r_b86a88a0b021692f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b86a88a0b021692f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b86a88a0b021692f)]
    fn rust_b86a88a0b021692f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b86a88a0b021692f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b86a88a0b021692f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B86A88A0B021692F,
        GROUP_NAME,
        "count_rust_t_n_f_r_b86a88a0b021692f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b86a88a0b021692f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b86a88a0b021692f)]
    fn reference_b86a88a0b021692f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b86a88a0b021692f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9c4530129ac8188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9C4530129AC8188,
        GROUP_NAME,
        "count_rust_pattern_b9c4530129ac8188"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9c4530129ac8188)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9c4530129ac8188)]
    fn rust_b9c4530129ac8188(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9c4530129ac8188"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9c4530129ac8188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9C4530129AC8188,
        GROUP_NAME,
        "count_rust_pattern_b9c4530129ac8188"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9c4530129ac8188)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9c4530129ac8188)]
    fn reference_b9c4530129ac8188(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9c4530129ac8188"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9d7603074de9a19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B9D7603074DE9A19, GROUP_NAME, "count_rust_n_r_b9d7603074de9a19")]
    #[bench::empty(args = (0usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9d7603074de9a19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9d7603074de9a19)]
    fn rust_b9d7603074de9a19(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9d7603074de9a19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9d7603074de9a19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9D7603074DE9A19,
        GROUP_NAME,
        "count_rust_n_r_b9d7603074de9a19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9d7603074de9a19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9d7603074de9a19)]
    fn reference_b9d7603074de9a19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9d7603074de9a19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bae066660bf9b210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAE066660BF9B210,
        GROUP_NAME,
        "count_rust_pattern_bae066660bf9b210"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bae066660bf9b210)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bae066660bf9b210)]
    fn rust_bae066660bf9b210(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bae066660bf9b210"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bae066660bf9b210(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAE066660BF9B210,
        GROUP_NAME,
        "count_rust_pattern_bae066660bf9b210"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bae066660bf9b210)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bae066660bf9b210)]
    fn reference_bae066660bf9b210(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bae066660bf9b210"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bea947c0b79d26bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BEA947C0B79D26BD, GROUP_NAME, "count_rust_n_bea947c0b79d26bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bea947c0b79d26bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bea947c0b79d26bd)]
    fn rust_bea947c0b79d26bd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bea947c0b79d26bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bea947c0b79d26bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEA947C0B79D26BD,
        GROUP_NAME,
        "count_rust_n_bea947c0b79d26bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bea947c0b79d26bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bea947c0b79d26bd)]
    fn reference_bea947c0b79d26bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bea947c0b79d26bd"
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
                criterion::BenchmarkId::new(RUST_7B0025811BED76F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b0025811bed76f6(regime);
                    bencher.iter(|| rust_7b0025811bed76f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B0025811BED76F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b0025811bed76f6(regime);
                    bencher.iter(|| reference_7b0025811bed76f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C53804282BC4381.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c53804282bc4381(regime);
                    bencher.iter(|| rust_7c53804282bc4381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C53804282BC4381.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c53804282bc4381(regime);
                    bencher.iter(|| reference_7c53804282bc4381(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F1C140C38F93646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f1c140c38f93646(regime);
                    bencher.iter(|| rust_7f1c140c38f93646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F1C140C38F93646.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f1c140c38f93646(regime);
                    bencher.iter(|| reference_7f1c140c38f93646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F21E62A1E9BD40A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f21e62a1e9bd40a(regime);
                    bencher.iter(|| rust_7f21e62a1e9bd40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F21E62A1E9BD40A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f21e62a1e9bd40a(regime);
                    bencher.iter(|| reference_7f21e62a1e9bd40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F37D40C3911443E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f37d40c3911443e(regime);
                    bencher.iter(|| rust_7f37d40c3911443e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F37D40C3911443E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f37d40c3911443e(regime);
                    bencher.iter(|| reference_7f37d40c3911443e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8894CDB99566BF46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8894cdb99566bf46(regime);
                    bencher.iter(|| rust_8894cdb99566bf46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8894CDB99566BF46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8894cdb99566bf46(regime);
                    bencher.iter(|| reference_8894cdb99566bf46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88E9CDB995AEFF45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88e9cdb995aeff45(regime);
                    bencher.iter(|| rust_88e9cdb995aeff45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88E9CDB995AEFF45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88e9cdb995aeff45(regime);
                    bencher.iter(|| reference_88e9cdb995aeff45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89D1BD1960E02E88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89d1bd1960e02e88(regime);
                    bencher.iter(|| rust_89d1bd1960e02e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89D1BD1960E02E88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89d1bd1960e02e88(regime);
                    bencher.iter(|| reference_89d1bd1960e02e88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CD5FD6A32625B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cd5fd6a32625b86(regime);
                    bencher.iter(|| rust_8cd5fd6a32625b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CD5FD6A32625B86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cd5fd6a32625b86(regime);
                    bencher.iter(|| reference_8cd5fd6a32625b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_952C5F47CB789409.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_952c5f47cb789409(regime);
                    bencher.iter(|| rust_952c5f47cb789409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_952C5F47CB789409.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_952c5f47cb789409(regime);
                    bencher.iter(|| reference_952c5f47cb789409(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_993293AAC988AFE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_993293aac988afe1(regime);
                    bencher.iter(|| rust_993293aac988afe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_993293AAC988AFE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_993293aac988afe1(regime);
                    bencher.iter(|| reference_993293aac988afe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99E220054F2EEE05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99e220054f2eee05(regime);
                    bencher.iter(|| rust_99e220054f2eee05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99E220054F2EEE05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99e220054f2eee05(regime);
                    bencher.iter(|| reference_99e220054f2eee05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B05626AC8AE57BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b05626ac8ae57bc(regime);
                    bencher.iter(|| rust_9b05626ac8ae57bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B05626AC8AE57BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b05626ac8ae57bc(regime);
                    bencher.iter(|| reference_9b05626ac8ae57bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B88CF4A31052F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b88cf4a31052f08(regime);
                    bencher.iter(|| rust_9b88cf4a31052f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B88CF4A31052F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b88cf4a31052f08(regime);
                    bencher.iter(|| reference_9b88cf4a31052f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FB42B9A455B4FC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fb42b9a455b4fc7(regime);
                    bencher.iter(|| rust_9fb42b9a455b4fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB42B9A455B4FC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb42b9a455b4fc7(regime);
                    bencher.iter(|| reference_9fb42b9a455b4fc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0166033A3921817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0166033a3921817(regime);
                    bencher.iter(|| rust_a0166033a3921817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0166033A3921817.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0166033a3921817(regime);
                    bencher.iter(|| reference_a0166033a3921817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3E9723D8453FE38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3e9723d8453fe38(regime);
                    bencher.iter(|| rust_a3e9723d8453fe38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3E9723D8453FE38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3e9723d8453fe38(regime);
                    bencher.iter(|| reference_a3e9723d8453fe38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3E97D3D845410E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3e97d3d845410e9(regime);
                    bencher.iter(|| rust_a3e97d3d845410e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3E97D3D845410E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3e97d3d845410e9(regime);
                    bencher.iter(|| reference_a3e97d3d845410e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A45834F8014AFAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a45834f8014afaa5(regime);
                    bencher.iter(|| rust_a45834f8014afaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A45834F8014AFAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a45834f8014afaa5(regime);
                    bencher.iter(|| reference_a45834f8014afaa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5662E9987B218F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5662e9987b218f8(regime);
                    bencher.iter(|| rust_a5662e9987b218f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5662E9987B218F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5662e9987b218f8(regime);
                    bencher.iter(|| reference_a5662e9987b218f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A93031A9DABFE5FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a93031a9dabfe5fc(regime);
                    bencher.iter(|| rust_a93031a9dabfe5fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A93031A9DABFE5FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a93031a9dabfe5fc(regime);
                    bencher.iter(|| reference_a93031a9dabfe5fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9D247494524977D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9d247494524977d(regime);
                    bencher.iter(|| rust_a9d247494524977d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9D247494524977D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9d247494524977d(regime);
                    bencher.iter(|| reference_a9d247494524977d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA7BD46602F4AB70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa7bd46602f4ab70(regime);
                    bencher.iter(|| rust_aa7bd46602f4ab70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA7BD46602F4AB70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa7bd46602f4ab70(regime);
                    bencher.iter(|| reference_aa7bd46602f4ab70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB10D4660372CF64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab10d4660372cf64(regime);
                    bencher.iter(|| rust_ab10d4660372cf64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB10D4660372CF64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab10d4660372cf64(regime);
                    bencher.iter(|| reference_ab10d4660372cf64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEE621034033C921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aee621034033c921(regime);
                    bencher.iter(|| rust_aee621034033c921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEE621034033C921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aee621034033c921(regime);
                    bencher.iter(|| reference_aee621034033c921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B27141660743BDCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b27141660743bdce(regime);
                    bencher.iter(|| rust_b27141660743bdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B27141660743BDCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b27141660743bdce(regime);
                    bencher.iter(|| reference_b27141660743bdce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4AF724BE3169F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4af724be3169f80(regime);
                    bencher.iter(|| rust_b4af724be3169f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4AF724BE3169F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4af724be3169f80(regime);
                    bencher.iter(|| reference_b4af724be3169f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B86A88A0B021692F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b86a88a0b021692f(regime);
                    bencher.iter(|| rust_b86a88a0b021692f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B86A88A0B021692F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b86a88a0b021692f(regime);
                    bencher.iter(|| reference_b86a88a0b021692f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9C4530129AC8188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9c4530129ac8188(regime);
                    bencher.iter(|| rust_b9c4530129ac8188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9C4530129AC8188.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9c4530129ac8188(regime);
                    bencher.iter(|| reference_b9c4530129ac8188(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9D7603074DE9A19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9d7603074de9a19(regime);
                    bencher.iter(|| rust_b9d7603074de9a19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9D7603074DE9A19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9d7603074de9a19(regime);
                    bencher.iter(|| reference_b9d7603074de9a19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAE066660BF9B210.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bae066660bf9b210(regime);
                    bencher.iter(|| rust_bae066660bf9b210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAE066660BF9B210.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bae066660bf9b210(regime);
                    bencher.iter(|| reference_bae066660bf9b210(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEA947C0B79D26BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bea947c0b79d26bd(regime);
                    bencher.iter(|| rust_bea947c0b79d26bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEA947C0B79D26BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bea947c0b79d26bd(regime);
                    bencher.iter(|| reference_bea947c0b79d26bd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7B0025811BED76F6 , REFERENCE_7B0025811BED76F6 , RUST_7C53804282BC4381 , REFERENCE_7C53804282BC4381 , RUST_7F1C140C38F93646 , REFERENCE_7F1C140C38F93646 , RUST_7F21E62A1E9BD40A , REFERENCE_7F21E62A1E9BD40A , RUST_7F37D40C3911443E , REFERENCE_7F37D40C3911443E , RUST_8894CDB99566BF46 , REFERENCE_8894CDB99566BF46 , RUST_88E9CDB995AEFF45 , REFERENCE_88E9CDB995AEFF45 , RUST_89D1BD1960E02E88 , REFERENCE_89D1BD1960E02E88 , RUST_8CD5FD6A32625B86 , REFERENCE_8CD5FD6A32625B86 , RUST_952C5F47CB789409 , REFERENCE_952C5F47CB789409 , RUST_993293AAC988AFE1 , REFERENCE_993293AAC988AFE1 , RUST_99E220054F2EEE05 , REFERENCE_99E220054F2EEE05 , RUST_9B05626AC8AE57BC , REFERENCE_9B05626AC8AE57BC , RUST_9B88CF4A31052F08 , REFERENCE_9B88CF4A31052F08 , RUST_9FB42B9A455B4FC7 , REFERENCE_9FB42B9A455B4FC7 , RUST_A0166033A3921817 , REFERENCE_A0166033A3921817 , RUST_A3E9723D8453FE38 , REFERENCE_A3E9723D8453FE38 , RUST_A3E97D3D845410E9 , REFERENCE_A3E97D3D845410E9 , RUST_A45834F8014AFAA5 , REFERENCE_A45834F8014AFAA5 , RUST_A5662E9987B218F8 , REFERENCE_A5662E9987B218F8 , RUST_A93031A9DABFE5FC , REFERENCE_A93031A9DABFE5FC , RUST_A9D247494524977D , REFERENCE_A9D247494524977D , RUST_AA7BD46602F4AB70 , REFERENCE_AA7BD46602F4AB70 , RUST_AB10D4660372CF64 , REFERENCE_AB10D4660372CF64 , RUST_AEE621034033C921 , REFERENCE_AEE621034033C921 , RUST_B27141660743BDCE , REFERENCE_B27141660743BDCE , RUST_B4AF724BE3169F80 , REFERENCE_B4AF724BE3169F80 , RUST_B86A88A0B021692F , REFERENCE_B86A88A0B021692F , RUST_B9C4530129AC8188 , REFERENCE_B9C4530129AC8188 , RUST_B9D7603074DE9A19 , REFERENCE_B9D7603074DE9A19 , RUST_BAE066660BF9B210 , REFERENCE_BAE066660BF9B210 , RUST_BEA947C0B79D26BD , REFERENCE_BEA947C0B79D26BD] , } , } ,);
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
